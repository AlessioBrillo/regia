//! `cargo run -p regia-domain --features synthetic --example act -- --store target/demo-store.jsonl --circle <uuid-v7> --audit-store target/demo-audit.jsonl --q anna`
//!
//! Drives the WF-03 reference state machine from a captured task to a content-free audit
//! record. It is a demo of the domain contract, not a policy engine, a workflow runtime or a
//! storage decision: the policy decision is supplied by the caller, and no cryptographic
//! primitive is implemented here (ADR-007 remains proposed). By default the proposal and
//! policy-context hashes are derived from the real inputs with the demo-only helpers in
//! [`regia_domain::fingerprint`]; explicit overrides exist to reproduce negative cases.
//! A content-free reminder is appended only when an allowed action completes, and only when the
//! caller supplies both `--due-at` and `--reminder-store` (WF-05 data shape, not a scheduler).

use std::{
    env,
    fmt::Write as _,
    fs::{self, OpenOptions},
    io::{self, Write as _},
    path::{Path, PathBuf},
    process::ExitCode,
};

use regia_domain::{
    Approval, AuditDecision, AuditEvent, AuditRecord, AuditResult, CircleId, Envelope, Object,
    ObjectId, PolicyContextHash, PolicyVersion, PrincipalId, ProposalHash, ReadDecision, ReadView,
    Reminder, ReminderRecord, Reversibility, RiskClass, SourceRef, Task, Timestamp,
    TransitionContext, Withheld, Workflow, WorkflowEvent, WorkflowState,
    policy_context_fingerprint, proposal_fingerprint, should_remind,
    synthetic::{ActionDraft, propose_action_for_task},
};
use time::{Duration, OffsetDateTime, format_description::well_known::Rfc3339};

/// A declared synthetic principal: stable across runs so the audit can attribute an action.
const DEMO_PRINCIPAL: &str = "01a21ee0-d408-7000-8000-000000000002";
const DEMO_APPROVER: &str = "01a21ee0-d408-7000-8000-000000000003";
const DEFAULT_POLICY_HASH: &str = "demo-policy-v1";
const DEFAULT_PROPOSAL_HASH: &str = "demo-proposal-v1";

/// The caller-supplied policy decision. There is no implicit allow.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PolicyChoice {
    Allow,
    Deny,
}

impl PolicyChoice {
    fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
        }
    }
}

struct Args {
    store: PathBuf,
    audit_store: PathBuf,
    circle: CircleId,
    object: Option<ObjectId>,
    needle: Option<String>,
    policy: PolicyChoice,
    principal: PrincipalId,
    approver: PrincipalId,
    risk_class: RiskClass,
    reversibility: Reversibility,
    policy_version: String,
    /// `None` means "derive from the real policy context"; `Some` is an explicit override.
    policy_hash: Option<String>,
    /// `None` means "derive from the real proposal"; `Some` is an explicit override.
    proposal_hash: Option<String>,
    idempotency_key: String,
    action_type: String,
    /// Explicit RFC 3339 due time; present only together with `reminder_store`.
    due_at: Option<Timestamp>,
    /// Separate content-free JSONL store for reminders.
    reminder_store: Option<PathBuf>,
}

fn parse_policy(value: &str) -> Result<PolicyChoice, String> {
    match value {
        "allow" => Ok(PolicyChoice::Allow),
        "deny" => Ok(PolicyChoice::Deny),
        other => Err(format!("--policy must be allow or deny, got {other}")),
    }
}

fn parse_risk_class(value: &str) -> Result<RiskClass, String> {
    match value {
        "low" => Ok(RiskClass::Low),
        "elevated" => Ok(RiskClass::Elevated),
        "critical" => Ok(RiskClass::Critical),
        other => Err(format!(
            "--risk-class must be low|elevated|critical, got {other}"
        )),
    }
}

fn parse_reversibility(value: &str) -> Result<Reversibility, String> {
    match value {
        "cancellable" => Ok(Reversibility::Cancellable),
        "compensable" => Ok(Reversibility::Compensable),
        "irreversible" => Ok(Reversibility::Irreversible),
        other => Err(format!(
            "--reversibility must be cancellable|compensable|irreversible, got {other}"
        )),
    }
}

fn parse_due_at(raw: &str) -> Result<Timestamp, String> {
    let parsed = OffsetDateTime::parse(raw, &Rfc3339)
        .map_err(|e| format!("--due-at must be RFC 3339: {e}"))?;
    Ok(Timestamp(parsed))
}

/// Reminder flags are all-or-nothing and never alias the other stores.
fn validate_reminder_args(
    due_at: Option<Timestamp>,
    reminder_store: Option<&PathBuf>,
    store_abs: &Path,
    audit_abs: &Path,
) -> Result<(), String> {
    if due_at.is_some() != reminder_store.is_some() {
        return Err("--due-at and --reminder-store must be supplied together".to_owned());
    }
    if let Some(path) = reminder_store {
        let reminder_abs =
            std::path::absolute(path).map_err(|e| format!("invalid --reminder-store path: {e}"))?;
        if reminder_abs == store_abs || reminder_abs == audit_abs {
            return Err("--reminder-store must differ from --store and --audit-store".to_owned());
        }
    }
    Ok(())
}

fn parse_args() -> Result<Args, String> {
    let mut store = None;
    let mut audit_store = None;
    let mut circle = None;
    let mut object = None;
    let mut needle = None;
    let mut policy = PolicyChoice::Deny;
    let mut principal = DEMO_PRINCIPAL
        .parse::<PrincipalId>()
        .map_err(|e| format!("invalid demo principal: {e}"))?;
    let mut approver = DEMO_APPROVER
        .parse::<PrincipalId>()
        .map_err(|e| format!("invalid demo approver: {e}"))?;
    let mut risk_class = RiskClass::Low;
    let mut reversibility = Reversibility::Cancellable;
    let mut policy_version = "demo-policy-v1".to_owned();
    let mut policy_hash = None;
    let mut proposal_hash = None;
    let mut idempotency_key = "demo-idem-v1".to_owned();
    let mut action_type = "create_task".to_owned();
    let mut due_at = None;
    let mut reminder_store = None;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--store" => store = Some(PathBuf::from(value("--store")?)),
            "--audit-store" => audit_store = Some(PathBuf::from(value("--audit-store")?)),
            "--circle" => {
                let raw = value("--circle")?;
                circle = Some(
                    raw.parse::<CircleId>()
                        .map_err(|e| format!("--circle: {e}"))?,
                );
            }
            "--object" => {
                let raw = value("--object")?;
                object = Some(
                    raw.parse::<ObjectId>()
                        .map_err(|e| format!("--object: {e}"))?,
                );
            }
            "--q" => needle = Some(value("--q")?),
            "--policy" => policy = parse_policy(&value("--policy")?)?,
            "--principal" => {
                let raw = value("--principal")?;
                principal = raw
                    .parse::<PrincipalId>()
                    .map_err(|e| format!("--principal: {e}"))?;
            }
            "--approver" => {
                let raw = value("--approver")?;
                approver = raw
                    .parse::<PrincipalId>()
                    .map_err(|e| format!("--approver: {e}"))?;
            }
            "--risk-class" => risk_class = parse_risk_class(&value("--risk-class")?)?,
            "--reversibility" => reversibility = parse_reversibility(&value("--reversibility")?)?,
            "--policy-version" => policy_version = value("--policy-version")?,
            "--policy-hash" => policy_hash = Some(value("--policy-hash")?),
            "--proposal-hash" => proposal_hash = Some(value("--proposal-hash")?),
            "--idempotency-key" => idempotency_key = value("--idempotency-key")?,
            "--action-type" => action_type = value("--action-type")?,
            "--due-at" => due_at = Some(parse_due_at(&value("--due-at")?)?),
            "--reminder-store" => reminder_store = Some(PathBuf::from(value("--reminder-store")?)),
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    let store = store.ok_or("--store is required")?;
    let audit_store = audit_store.ok_or("--audit-store is required")?;
    let store_abs =
        std::path::absolute(&store).map_err(|e| format!("invalid --store path: {e}"))?;
    let audit_abs = std::path::absolute(&audit_store)
        .map_err(|e| format!("invalid --audit-store path: {e}"))?;
    if store_abs == audit_abs {
        return Err("--store and --audit-store must differ".to_owned());
    }
    validate_reminder_args(due_at, reminder_store.as_ref(), &store_abs, &audit_abs)?;
    // Fail closed: without a circle nothing is read from the store.
    let circle = circle.ok_or("--circle is required")?;
    if object.is_none() && needle.is_none() {
        return Err("--object or --q is required".to_owned());
    }
    Ok(Args {
        store,
        audit_store,
        circle,
        object,
        needle,
        policy,
        principal,
        approver,
        risk_class,
        reversibility,
        policy_version,
        policy_hash,
        proposal_hash,
        idempotency_key,
        action_type,
        due_at,
        reminder_store,
    })
}

/// The one selected task and the counts of refused/withheld lines.
struct Selection {
    task: Task,
    refused: usize,
    withheld_label: usize,
    withheld_circle: usize,
}

/// Selects exactly one visible task; an ambiguous match is a refusal.
fn select_task(args: &Args) -> Result<Selection, String> {
    let jsonl = fs::read_to_string(&args.store)
        .map_err(|e| format!("cannot read {}: {e}", args.store.display()))?;
    let view = ReadView::owner(args.circle);
    let needle_lower = args.needle.as_ref().map(|n| n.to_lowercase());
    let mut refused = 0usize;
    let mut withheld_label = 0usize;
    let mut withheld_circle = 0usize;
    let mut candidates: Vec<Task> = Vec::new();

    for line in jsonl.lines() {
        let envelope: Envelope = if let Ok(e) = serde_json::from_str(line) {
            e
        } else {
            refused += 1;
            continue;
        };
        match view.evaluate(&envelope) {
            ReadDecision::Withheld(Withheld::Label) => {
                withheld_label += 1;
                continue;
            }
            ReadDecision::Withheld(Withheld::Circle) => {
                withheld_circle += 1;
                continue;
            }
            ReadDecision::Show => {}
        }
        let Object::Task(task) = envelope.object() else {
            continue;
        };
        let selected = match (&args.object, &needle_lower) {
            (Some(id), _) => task.header.id == *id,
            (None, Some(needle)) => task.title.value.to_lowercase().contains(needle),
            (None, None) => false,
        };
        if selected {
            candidates.push(task.clone());
        }
    }
    if candidates.is_empty() {
        return Err(format!(
            "no visible task selected; refused lines: {refused}, withheld: {} (label: {withheld_label}, circle: {withheld_circle})",
            withheld_label + withheld_circle
        ));
    }
    if candidates.len() != 1 {
        return Err(format!(
            "expected exactly one visible task, found {}; use --object to disambiguate",
            candidates.len()
        ));
    }
    Ok(Selection {
        task: candidates
            .pop()
            .ok_or_else(|| "no visible task selected".to_owned())?,
        refused,
        withheld_label,
        withheld_circle,
    })
}

/// Advances the reference state machine; a denial is never mapped to an allow.
fn drive(
    workflow: &mut Workflow,
    ctx: &TransitionContext<'_>,
    policy: PolicyChoice,
    approver: PrincipalId,
    proposal_hash: &ProposalHash,
    target_circle: CircleId,
    output: &mut String,
) -> Result<(AuditDecision, AuditResult), String> {
    macro_rules! step {
        ($event:expr) => {{
            let event = $event;
            workflow
                .transition(&event, ctx)
                .map_err(|e| format!("transition refused: {e}"))?;
            let _ = writeln!(output, "event: {event:?}  state: {:?}", workflow.state());
        }};
    }

    step!(WorkflowEvent::ContextResolved);
    step!(WorkflowEvent::PlanDrafted);
    step!(WorkflowEvent::SchemaValidated);
    step!(WorkflowEvent::PolicyEvaluated);

    match policy {
        PolicyChoice::Deny => {
            step!(WorkflowEvent::Denied);
            Ok((AuditDecision::Deny, AuditResult::NotAttempted))
        }
        PolicyChoice::Allow => {
            step!(WorkflowEvent::ApprovalRequired);
            print!("approve this action? [y/N] ");
            io::stdout()
                .flush()
                .map_err(|e| format!("cannot flush stdout: {e}"))?;
            let mut answer = String::new();
            io::stdin()
                .read_line(&mut answer)
                .map_err(|e| format!("cannot read approval: {e}"))?;
            if answer.trim().eq_ignore_ascii_case("y") {
                let approval = Approval {
                    approver,
                    at: ctx.now,
                    expires_at: Timestamp(ctx.now.0 + Duration::minutes(5)),
                    proposal_hash: proposal_hash.clone(),
                    target_circle,
                };
                step!(WorkflowEvent::Approved { approval });
                step!(WorkflowEvent::ExecutionStarted);
                step!(WorkflowEvent::Succeeded);
                step!(WorkflowEvent::Reconciled);
                step!(WorkflowEvent::Completed);
                Ok((AuditDecision::Allow, AuditResult::Succeeded))
            } else {
                let _ = writeln!(output, "approval: withheld");
                Ok((AuditDecision::Deny, AuditResult::NotAttempted))
            }
        }
    }
}

/// Everything the workflow needs, with the caller-supplied hashes kept opaque.
struct Prepared {
    workflow: Workflow,
    requester: PrincipalId,
    proposal_hash: ProposalHash,
    policy_hash: PolicyContextHash,
    action_id: ObjectId,
    target_circle: CircleId,
    source_refs: Vec<SourceRef>,
    policy_version: PolicyVersion,
}

fn prepare(task: &Task, args: &Args, now: Timestamp) -> Result<Prepared, String> {
    let requester = args.principal;
    // The context hash is derived first: it is a field of the proposal, so the proposal hash
    // must be taken from the finished value (otherwise PolicyEvaluated would refuse it).
    let context_hash_text = match &args.policy_hash {
        Some(value) => value.clone(),
        None => policy_context_fingerprint(
            args.policy.as_str(),
            &args.policy_version,
            args.circle,
            requester,
        )
        .map_err(|e| format!("cannot derive policy context hash: {e}"))?
        .as_str()
        .to_owned(),
    };
    let expires_at = Timestamp(now.0 + Duration::minutes(10));
    let proposal = propose_action_for_task(
        task,
        requester,
        ActionDraft {
            action_type: &args.action_type,
            policy_context_hash: &context_hash_text,
            idempotency_key: &args.idempotency_key,
            risk_class: args.risk_class,
            reversibility: args.reversibility,
            expires_at,
        },
    )
    .map_err(|e| format!("cannot propose action: {e}"))?;
    let action_id = proposal.id;
    let target_circle = proposal.target_circle;
    let source_refs = proposal.source_refs.clone();
    let proposal_hash_text = match &args.proposal_hash {
        Some(value) => value.clone(),
        None => proposal_fingerprint(&proposal)
            .map_err(|e| format!("cannot derive proposal hash: {e}"))?
            .as_str()
            .to_owned(),
    };
    let policy_hash = PolicyContextHash::new(&context_hash_text).map_err(|e| e.to_string())?;
    let proposal_hash = ProposalHash::new(&proposal_hash_text).map_err(|e| e.to_string())?;
    let policy_version = PolicyVersion::new(&args.policy_version).map_err(|e| e.to_string())?;
    Ok(Prepared {
        workflow: Workflow::new(proposal),
        requester,
        proposal_hash,
        policy_hash,
        action_id,
        target_circle,
        source_refs,
        policy_version,
    })
}

fn append_line(path: &Path, line: &str) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    writeln!(file, "{line}").map_err(|e| format!("cannot append {}: {e}", path.display()))
}

/// The facts a caller needs to render, written to the audit store without content.
struct Outcome {
    now: Timestamp,
    requester: PrincipalId,
    approver: PrincipalId,
    action_id: ObjectId,
    target_circle: CircleId,
    decision: AuditDecision,
    result: AuditResult,
    policy_version: PolicyVersion,
    source_refs: Vec<SourceRef>,
    state: WorkflowState,
    refused: usize,
    withheld_label: usize,
    withheld_circle: usize,
}

fn finish(args: &Args, outcome: Outcome) -> Result<(), String> {
    let Outcome {
        now,
        requester,
        approver,
        action_id,
        target_circle,
        decision,
        result,
        policy_version,
        source_refs,
        state,
        refused,
        withheld_label,
        withheld_circle,
    } = outcome;
    let audit = AuditEvent::new(AuditRecord {
        at: now,
        actor: requester,
        action: action_id,
        decision,
        policy_version,
        result,
        source_refs,
    });
    let audit_line =
        serde_json::to_string(&audit).map_err(|e| format!("serialisation failed: {e}"))?;
    // The emission rule is shared with the domain tests. A denied, unapproved or merely
    // attempted action can never schedule a reminder.
    let reminder = if should_remind(decision, result, state) {
        match (args.due_at, &args.reminder_store) {
            (Some(due_at), Some(_)) => {
                let record = ReminderRecord {
                    action: action_id,
                    circle: target_circle,
                    owner: requester,
                    created_at: now,
                    due_at,
                };
                Some(Reminder::new(record).map_err(|e| e.to_string())?)
            }
            _ => None,
        }
    } else {
        None
    };
    let reminder_line = reminder
        .as_ref()
        .map(|value| serde_json::to_string(value).map_err(|e| format!("serialisation failed: {e}")))
        .transpose()?;
    let mut output = String::new();
    let _ = writeln!(output, "id: {action_id}");
    let _ = writeln!(output, "circle: {target_circle}");
    let _ = writeln!(output, "principal: {requester}");
    let _ = writeln!(output, "approver: {approver}");
    let _ = writeln!(output, "state: {state:?}");
    let _ = writeln!(output, "decision: {decision:?}  result: {result:?}");
    let _ = writeln!(output, "sources: {}", audit.source_refs().len());
    let _ = writeln!(
        output,
        "refused lines: {refused}  withheld: {} (label: {withheld_label}, circle: {withheld_circle})",
        withheld_label + withheld_circle
    );
    let _ = writeln!(output, "audit: {}", args.audit_store.display());
    if let Some(value) = &reminder {
        let _ = writeln!(output, "reminder: {} due {}", value.id(), value.due_at().0);
    } else if args.due_at.is_some() {
        let _ = writeln!(output, "reminder: not scheduled (action did not complete)");
    }
    if let Some(path) = &args.reminder_store {
        let _ = writeln!(output, "reminder store: {}", path.display());
    }
    if args.policy == PolicyChoice::Allow
        && (args.policy_hash.as_deref() == Some(DEFAULT_POLICY_HASH)
            || args.proposal_hash.as_deref() == Some(DEFAULT_PROPOSAL_HASH))
    {
        let _ = writeln!(
            output,
            "warning: demo hash values in use; approval binding is not meaningful"
        );
    }

    // Last line of defence: never write or print content, even if a future change leaks it.
    if audit_line.contains("CANARY-")
        || reminder_line
            .as_deref()
            .is_some_and(|line| line.contains("CANARY-"))
        || output.contains("CANARY-")
    {
        return Err("canary found; refusing to write or print".to_owned());
    }
    append_line(&args.audit_store, &audit_line)?;
    if let (Some(path), Some(line)) = (&args.reminder_store, &reminder_line) {
        append_line(path, line)?;
    }
    print!("{output}");
    Ok(())
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("act: {e}");
            eprintln!(
                "usage: act --store <file.jsonl> --audit-store <file.jsonl> --circle <uuid-v7> (--object <id> | --q <text>) [--policy allow|deny] [--principal <uuid-v7>] [--approver <uuid-v7>] [--risk-class low|elevated|critical] [--reversibility cancellable|compensable|irreversible] [--policy-version <text>] [--policy-hash <text>] [--proposal-hash <text>] [--idempotency-key <text>] [--action-type <text>] [--due-at <rfc3339> --reminder-store <file.jsonl>]"
            );
            return ExitCode::from(2);
        }
    };

    let now = Timestamp(OffsetDateTime::now_utc());
    // Fail before any side effect: an invalid window must not leave an audit without a reminder.
    if let Some(due_at) = args.due_at
        && due_at <= now
    {
        eprintln!("act: --due-at must be in the future");
        return ExitCode::from(2);
    }
    let Selection {
        task,
        refused,
        withheld_label,
        withheld_circle,
    } = match select_task(&args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("act: {e}");
            return ExitCode::FAILURE;
        }
    };

    let Prepared {
        mut workflow,
        requester,
        proposal_hash,
        policy_hash,
        action_id,
        target_circle,
        source_refs,
        policy_version,
    } = match prepare(&task, &args, now) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("act: {e}");
            return ExitCode::FAILURE;
        }
    };
    let ctx = TransitionContext {
        now,
        proposal_hash: &proposal_hash,
        policy_context_hash: &policy_hash,
    };
    let mut output = String::new();
    let (decision, result) = match drive(
        &mut workflow,
        &ctx,
        args.policy,
        args.approver,
        &proposal_hash,
        target_circle,
        &mut output,
    ) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("act: {e}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(e) = finish(
        &args,
        Outcome {
            now,
            requester,
            approver: args.approver,
            action_id,
            target_circle,
            decision,
            result,
            policy_version,
            source_refs,
            state: workflow.state(),
            refused,
            withheld_label,
            withheld_circle,
        },
    ) {
        eprintln!("act: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
