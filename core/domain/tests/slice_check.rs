//! Repeatable, cross-platform verification of the domain-level slice.
//!
//! Mirrors `just slice-check` without bash or nested cargo, so the same invariants run on
//! Windows and inside the gate. This is a demo of decided types, not a product or an ADR:
//! storage, sync, policy engine, keys and workflow runtime stay open.

#![cfg(feature = "synthetic")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

use regia_domain::{
    Approval, AreaId, Assertion, AuditDecision, AuditEvent, AuditRecord, AuditResult, CircleId,
    Confidentiality, Envelope, Object, ObjectId, PolicyContextHash, PolicyVersion, PrincipalId,
    ProposalHash, ReadDecision, ReadView, Reminder, ReminderRecord, Reversibility, RiskClass, Task,
    Timestamp, TransitionContext, Withheld, Workflow, WorkflowEvent, WorkflowState,
    policy_context_fingerprint, proposal_fingerprint, should_remind,
    synthetic::{
        ActionDraft, CaptureError, capture_text_in_circle, confirm_due, confirm_proposed,
        inspect::{inspect_audit, inspect_reminders},
        jsonl::{append_line, read_envelopes, read_lines},
        propose_action_for_task, propose_area, reminder_due, search_envelopes,
        verify::{VerifyInput, verify_stores},
    },
};
use time::OffsetDateTime;

fn at(secs: i64) -> Timestamp {
    Timestamp(OffsetDateTime::from_unix_timestamp(secs).expect("in range"))
}

fn target_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target");
    fs::create_dir_all(&dir).expect("create target dir");
    dir
}

fn note(raw: &Path, text: impl AsRef<str>) {
    append_line(raw, text.as_ref()).expect("append raw note");
}

fn capture_and_review(raw: &Path, circle: CircleId) -> (Task, AreaId) {
    let captured =
        capture_text_in_circle("Synthetic: call Anna tomorrow", circle, at(0)).expect("capture");
    note(raw, format!("capture: {}", captured.header.id));
    let area = AreaId::new();
    let proposed = propose_area(&captured, area).expect("proposed area");
    let proposed_fact = proposed.header.area.as_ref().expect("proposed area fact");
    assert_eq!(proposed_fact.assertion, Assertion::Proposed);
    assert!(proposed_fact.provenance.sources().next().is_some());
    let confirmed = confirm_proposed(&proposed).expect("confirmed area");
    let confirmed_fact = confirmed.header.area.as_ref().expect("confirmed area fact");
    assert_eq!(confirmed_fact.assertion, Assertion::Confirmed);
    assert_eq!(confirmed_fact.provenance, proposed_fact.provenance);
    assert!(confirmed_fact.provenance.sources().next().is_some());
    note(
        raw,
        format!("area: {area} [confirmed], proposal cites the capture"),
    );
    (confirmed, area)
}

fn refuse_canary(raw: &Path, circle: CircleId) {
    assert_eq!(
        capture_text_in_circle("CANARY-1-2", circle, at(0)),
        Err(CaptureError::CanaryInput)
    );
    note(raw, "canary capture refused");
}

fn fill_store(store: &Path, circle: CircleId, confirmed: &Task) {
    let outside = capture_text_in_circle("Synthetic: call Anna elsewhere", CircleId::new(), at(0))
        .expect("outside circle");
    let mut restricted = capture_text_in_circle("Synthetic: call Anna restricted", circle, at(0))
        .expect("restricted");
    restricted.header.confidentiality = Confidentiality::Restricted;
    // Canary content lives only in a withheld object: the query must not leak it.
    "CANARY-9-9 hidden".clone_into(&mut restricted.title.value);
    for task in [confirmed.clone(), outside, restricted] {
        let envelope = Envelope::new(Object::Task(task)).expect("valid envelope");
        let line = serde_json::to_string(&envelope).expect("serialise envelope");
        append_line(store, &line).expect("append envelope");
    }
}

fn cited_query(store: &Path, raw: &Path, circle: CircleId, area: AreaId) {
    let report = read_envelopes(store).expect("read store");
    assert_eq!(report.refused(), 0);
    let view = ReadView::owner(circle);
    let mut visible = Vec::new();
    let mut withheld_label = 0;
    let mut withheld_circle = 0;
    for envelope in report.envelopes() {
        match view.evaluate(envelope) {
            ReadDecision::Show => visible.push(envelope.clone()),
            ReadDecision::Withheld(Withheld::Label) => withheld_label += 1,
            ReadDecision::Withheld(Withheld::Circle) => withheld_circle += 1,
        }
    }
    assert_eq!(visible.len(), 1);
    assert_eq!((withheld_label, withheld_circle), (1, 1));

    // A view scoped to another circle renders nothing: no matching circle means no objects.
    let stranger = ReadView::owner(CircleId::new());
    assert_eq!(
        report
            .envelopes()
            .filter(|envelope| matches!(stranger.evaluate(envelope), ReadDecision::Show))
            .count(),
        0
    );
    note(raw, "query without a matching circle shows no object");

    let search = search_envelopes(visible.iter().map(Some), "anna");
    assert_eq!(search.matches.len(), 1);
    let found = &search.matches[0];
    assert_eq!(found.area, Some(area));
    assert_eq!(found.area_assertion, Some(Assertion::Confirmed));
    assert_eq!(found.sources.len(), 1);
    let mut rendered = format!(
        "id: {}\narea: {area} [confirmed]\ntext: {}\n",
        found.id, found.text
    );
    for source in &found.sources {
        let _ = writeln!(
            rendered,
            "source: {} locator: {:?} captured_at: {}",
            source.source, source.locator, source.captured_at
        );
    }
    assert!(!rendered.contains("CANARY-"));
    note(
        raw,
        format!(
            "query: matches {} withheld label {} circle {} refused {}",
            search.matches.len(),
            withheld_label,
            withheld_circle,
            report.refused()
        ),
    );
}

fn prepare(
    decision: &str,
    circle: CircleId,
    task: &Task,
) -> (Workflow, PrincipalId, ProposalHash, PolicyContextHash) {
    let requester = PrincipalId::new();
    let policy_hash = policy_context_fingerprint(decision, "demo-policy-v1", circle, requester)
        .expect("policy hash");
    let proposal = propose_action_for_task(
        task,
        requester,
        ActionDraft {
            action_type: "create_task",
            policy_context_hash: policy_hash.as_str(),
            idempotency_key: "slice-check-idem-v1",
            risk_class: RiskClass::Low,
            reversibility: Reversibility::Cancellable,
            expires_at: at(100),
        },
    )
    .expect("proposal");
    let proposal_hash = proposal_fingerprint(&proposal).expect("proposal hash");
    (
        Workflow::new(proposal),
        requester,
        proposal_hash,
        policy_hash,
    )
}

fn evaluate_to_policy(workflow: &mut Workflow, ctx: &TransitionContext<'_>) {
    for event in [
        WorkflowEvent::ContextResolved,
        WorkflowEvent::PlanDrafted,
        WorkflowEvent::SchemaValidated,
        WorkflowEvent::PolicyEvaluated,
    ] {
        workflow
            .transition(&event, ctx)
            .expect("policy evaluation step");
    }
}

fn write_audit(
    path: &Path,
    workflow: &Workflow,
    actor: PrincipalId,
    decision: AuditDecision,
    result: AuditResult,
) {
    let event = AuditEvent::new(AuditRecord {
        at: at(10),
        actor,
        action: *workflow.id(),
        target_circle: workflow.proposal().target_circle,
        decision,
        approver: workflow.approval().map(|approval| approval.approver),
        policy_version: PolicyVersion::new("demo-policy-v1").expect("policy version"),
        result,
        source_refs: workflow.proposal().source_refs.clone(),
    })
    .expect("allow has an approver");
    let line = serde_json::to_string(&event).expect("serialise audit");
    append_line(path, &line).expect("append audit");
}

fn act_default_deny(raw: &Path, audit: &Path, circle: CircleId, task: &Task) {
    let (mut workflow, requester, proposal_hash, policy_hash) = prepare("deny", circle, task);
    let ctx = TransitionContext {
        now: at(10),
        proposal_hash: &proposal_hash,
        policy_context_hash: &policy_hash,
    };
    evaluate_to_policy(&mut workflow, &ctx);
    workflow
        .transition(&WorkflowEvent::Denied, &ctx)
        .expect("deny");
    assert_eq!(workflow.state(), WorkflowState::Denied);
    assert!(!should_remind(
        AuditDecision::Deny,
        AuditResult::NotAttempted,
        workflow.state()
    ));
    write_audit(
        audit,
        &workflow,
        requester,
        AuditDecision::Deny,
        AuditResult::NotAttempted,
    );
    note(
        raw,
        "act: default deny -> Denied / NotAttempted, no reminder",
    );
}

fn act_withheld_approval(raw: &Path, audit: &Path, circle: CircleId, task: &Task) {
    let (mut workflow, requester, proposal_hash, policy_hash) = prepare("allow", circle, task);
    let ctx = TransitionContext {
        now: at(10),
        proposal_hash: &proposal_hash,
        policy_context_hash: &policy_hash,
    };
    evaluate_to_policy(&mut workflow, &ctx);
    workflow
        .transition(&WorkflowEvent::ApprovalRequired, &ctx)
        .expect("approval required");
    assert_eq!(workflow.state(), WorkflowState::ApprovalRequired);
    assert!(!should_remind(
        AuditDecision::Deny,
        AuditResult::NotAttempted,
        workflow.state()
    ));
    write_audit(
        audit,
        &workflow,
        requester,
        AuditDecision::Deny,
        AuditResult::NotAttempted,
    );
    note(
        raw,
        "act: allow + approval withheld -> ApprovalRequired, no reminder",
    );
}

fn act_approved(
    raw: &Path,
    audit: &Path,
    reminders: &Path,
    circle: CircleId,
    task: &Task,
) -> PrincipalId {
    let (mut workflow, requester, proposal_hash, policy_hash) = prepare("allow", circle, task);
    let ctx = TransitionContext {
        now: at(10),
        proposal_hash: &proposal_hash,
        policy_context_hash: &policy_hash,
    };
    evaluate_to_policy(&mut workflow, &ctx);
    workflow
        .transition(&WorkflowEvent::ApprovalRequired, &ctx)
        .expect("approval required");
    workflow
        .transition(
            &WorkflowEvent::Approved {
                approval: Approval {
                    approver: PrincipalId::new(),
                    at: at(10),
                    expires_at: at(15),
                    proposal_hash: proposal_hash.clone(),
                    target_circle: circle,
                },
            },
            &ctx,
        )
        .expect("approved");
    for event in [
        WorkflowEvent::ExecutionStarted,
        WorkflowEvent::Succeeded,
        WorkflowEvent::Reconciled,
        WorkflowEvent::Completed,
    ] {
        workflow.transition(&event, &ctx).expect("completion step");
    }
    assert_eq!(workflow.state(), WorkflowState::Completed);
    assert!(should_remind(
        AuditDecision::Allow,
        AuditResult::Succeeded,
        workflow.state()
    ));
    write_audit(
        audit,
        &workflow,
        requester,
        AuditDecision::Allow,
        AuditResult::Succeeded,
    );
    // The due date comes from the task, confirmed by a person, not from a flag.
    let task = confirm_due(task, at(100)).expect("confirm due");
    let due_at = reminder_due(&task, None, at(10)).expect("confirmed and in the future");
    let reminder = Reminder::new(ReminderRecord {
        action: *workflow.id(),
        circle,
        owner: requester,
        created_at: at(10),
        due_at,
    })
    .expect("valid reminder window");
    let line = serde_json::to_string(&reminder).expect("serialise reminder");
    append_line(reminders, &line).expect("append reminder");
    note(
        raw,
        format!(
            "act: allow + approval -> Completed, reminder due {}",
            reminder.due_at().0
        ),
    );
    requester
}

/// A complete, content-free audit/reminder pair in another circle: it must be withheld by a view
/// scoped to the demo circle, not mistaken for a visible record or for a verification failure.
fn write_foreign_circle_records(audit: &Path, reminders: &Path) -> (CircleId, PrincipalId) {
    let circle = CircleId::new();
    let owner = PrincipalId::new();
    let action = ObjectId::new();
    let event = AuditEvent::new(AuditRecord {
        at: at(20),
        actor: owner,
        action,
        target_circle: circle,
        decision: AuditDecision::Allow,
        approver: Some(PrincipalId::new()),
        policy_version: PolicyVersion::new("demo-policy-v1").expect("policy version"),
        result: AuditResult::Succeeded,
        source_refs: vec![],
    })
    .expect("valid audit");
    append_line(
        audit,
        &serde_json::to_string(&event).expect("serialise audit"),
    )
    .expect("append");
    let reminder = Reminder::new(ReminderRecord {
        action,
        circle,
        owner,
        created_at: at(20),
        due_at: at(200),
    })
    .expect("valid reminder");
    append_line(
        reminders,
        &serde_json::to_string(&reminder).expect("serialise reminder"),
    )
    .expect("append");
    (circle, owner)
}

#[test]
fn slice_check_end_to_end() {
    let dir = target_dir();
    let store = dir.join("slice-check-store.jsonl");
    let audit = dir.join("slice-check-audit.jsonl");
    let reminders = dir.join("slice-check-reminders.jsonl");
    let raw = dir.join("slice-check-raw.txt");
    for path in [&store, &audit, &reminders, &raw] {
        let _ = fs::remove_file(path);
    }
    note(
        &raw,
        "--- slice-check: synthetic domain-level invariants ---",
    );

    let circle = CircleId::new();
    let (confirmed, area) = capture_and_review(&raw, circle);
    refuse_canary(&raw, circle);
    fill_store(&store, circle, &confirmed);
    cited_query(&store, &raw, circle, area);

    act_default_deny(&raw, &audit, circle, &confirmed);
    act_withheld_approval(&raw, &audit, circle, &confirmed);
    let owner = act_approved(&raw, &audit, &reminders, circle, &confirmed);

    let (foreign_circle, _foreign_owner) = write_foreign_circle_records(&audit, &reminders);
    assert_ne!(foreign_circle, circle);
    assert_eq!(read_lines(&audit).expect("audit lines").len(), 4);
    assert_eq!(read_lines(&reminders).expect("reminder lines").len(), 2);
    let verification = verify_stores(VerifyInput {
        store: &store,
        circle,
        audit_store: Some(&audit),
        reminder_store: Some(&reminders),
    })
    .expect("verify stores");
    assert!(
        verification.is_pass(),
        "shared verifier failed: {:?}",
        verification.failures
    );
    assert_eq!(verification.audit_visible, 3);
    assert_eq!(verification.audit_withheld_circle, 1);
    assert_eq!(verification.reminder_visible, 1);
    assert_eq!(verification.reminder_withheld_circle, 1);
    note(
        &raw,
        "audit and reminder stores contain identifiers and times only",
    );
    note(
        &raw,
        "audit: 3 visible, 1 withheld circle; reminder: 1 visible, 1 withheld circle",
    );

    let audit_view = inspect_audit(&audit, circle).expect("audit view");
    assert_eq!(audit_view.visible.len(), 3);
    assert_eq!(audit_view.withheld_circle, 1);
    assert!(audit_view.is_clean());
    let due_view = inspect_reminders(&reminders, circle, owner, at(100)).expect("reminder view");
    assert_eq!(due_view.due.len(), 1);
    assert_eq!(due_view.upcoming.len(), 0);
    assert_eq!(due_view.withheld_circle, 1);
    assert!(due_view.is_clean());
    let upcoming_view =
        inspect_reminders(&reminders, circle, owner, at(99)).expect("reminder view");
    assert_eq!(upcoming_view.upcoming.len(), 1);
    let rendered = format!("{}{}", audit_view.render(), due_view.render());
    for token in ["Anna", "CANARY-", "payload", "prompt"] {
        assert!(!rendered.contains(token), "{token}");
    }
    note(&raw, "read-only audit and reminder views: PASS");
    note(&raw, "slice-check: PASS");
}
