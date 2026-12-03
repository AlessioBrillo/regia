//! Verification of the JSONL stores produced by the demo examples (AR-04, AR-12).
//!
//! This is a read-only checker for the artefacts of the domain-level slice: it says whether the
//! generated stores respect the invariants that the examples and the `slice_check` test promise.
//! It is demo-only, behind the `synthetic` feature: no storage, sync, policy or telemetry decision
//! is taken here (ADR-002/003/004/007/010 stay open; ADR-005 is accepted as a Cedar trial but no
//! policy engine is implemented in this demo). Audit and reminder records are scoped to the
//! declared circle: records from other circles are withheld and counted, not treated as visible
//! or as failures on their own. Domain rules (approver, blank version, due window) still apply to
//! every parsed record. A canary may exist in the store as long as the declared view withholds it;
//! it must never appear in an audit or reminder store. A reminder is
//! optional: the `act` example emits one only when the caller supplies both `--due-at` and
//! `--reminder-store`, so a completed action without a reminder is not a violation.

use std::{collections::HashSet, fmt::Write as _, path::Path};

use crate::{
    AuditDecision, AuditEvent, AuditResult, CircleId, PolicyVersion, ReadDecision, ReadView,
    Reminder, ReminderRecord, Withheld,
    synthetic::jsonl::{read_envelopes, read_lines},
};

/// Content tokens that must never reach a content-free store.
const FORBIDDEN_TOKENS: [&str; 5] = ["Anna", "CANARY-", "payload", "prompt", "\"text\""];

/// The stores to check. Audit and reminder stores are optional: a slice that has not yet
/// reached approval has legitimately produced none of them.
#[derive(Debug, Clone, Copy)]
pub struct VerifyInput<'a> {
    /// JSONL store of captured envelopes.
    pub store: &'a Path,
    /// Circle held by the local owner whose view is being checked.
    pub circle: CircleId,
    /// Content-free audit store, if the action has been evaluated.
    pub audit_store: Option<&'a Path>,
    /// Content-free reminder store, if a due time was supplied.
    pub reminder_store: Option<&'a Path>,
}

/// Outcome of a verification run. Failures are described without content: only counts and
/// identifiers are reported so that the report itself cannot leak what it checks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VerifyReport {
    /// Human-readable failures, prefixed with `store:`, `audit:` or `reminder:`.
    pub failures: Vec<String>,
    /// Envelopes the declared view may render.
    pub visible: usize,
    /// Malformed lines in the store, counted rather than silently dropped.
    pub refused: usize,
    /// Objects withheld because of their confidentiality label.
    pub withheld_label: usize,
    /// Objects withheld because they belong to another circle.
    pub withheld_circle: usize,
    /// Valid audit records read, including records from other circles.
    pub audit_lines: usize,
    /// Valid audit records in the declared circle.
    pub audit_visible: usize,
    /// Valid audit records withheld because they belong to another circle.
    pub audit_withheld_circle: usize,
    /// Malformed audit lines, counted rather than silently dropped.
    pub audit_refused: usize,
    /// Valid reminder records read, including records from other circles.
    pub reminder_lines: usize,
    /// Valid reminder records in the declared circle.
    pub reminder_visible: usize,
    /// Valid reminder records withheld because they belong to another circle.
    pub reminder_withheld_circle: usize,
    /// Malformed reminder lines, counted rather than silently dropped.
    pub reminder_refused: usize,
    /// Whether an audit store was supplied and therefore checked.
    pub audit_checked: bool,
    /// Whether a reminder store was supplied and therefore checked.
    pub reminder_checked: bool,
}

impl VerifyReport {
    /// Whether no invariant was violated.
    #[must_use]
    pub fn is_pass(&self) -> bool {
        self.failures.is_empty()
    }

    /// Renders the text report used by the `verify` example. Store-only runs print `SKIP` for
    /// stores that were not supplied, so a partially completed slice is not reported as a failure.
    #[must_use]
    pub fn render(&self, input: VerifyInput<'_>) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "store:        {}  visible {}  refused {}  withheld label {} circle {}",
            section_status(self, "store:", true),
            self.visible,
            self.refused,
            self.withheld_label,
            self.withheld_circle
        );
        let _ = writeln!(
            out,
            "audit:        {}  {} lines  visible {}  withheld circle {}  refused {}",
            section_status(self, "audit:", self.audit_checked),
            self.audit_lines,
            self.audit_visible,
            self.audit_withheld_circle,
            self.audit_refused
        );
        let _ = writeln!(
            out,
            "reminder:     {}  {} lines  visible {}  withheld circle {}  refused {}",
            section_status(self, "reminder:", self.reminder_checked),
            self.reminder_lines,
            self.reminder_visible,
            self.reminder_withheld_circle,
            self.reminder_refused
        );
        let _ = writeln!(
            out,
            "result:       {} ({})",
            if self.is_pass() { "PASS" } else { "FAIL" },
            input.store.display()
        );
        for failure in &self.failures {
            let _ = writeln!(out, "failure:      {failure}");
        }
        out
    }
}

fn section_status(report: &VerifyReport, prefix: &str, checked: bool) -> &'static str {
    if report
        .failures
        .iter()
        .any(|failure| failure.starts_with(prefix))
    {
        "FAIL"
    } else if checked {
        "PASS"
    } else {
        "SKIP"
    }
}

/// Checks the captured store and, when supplied, the audit and reminder stores.
///
/// # Errors
///
/// Returns an error when a supplied file cannot be read as UTF-8 text. Malformed *lines* are not
/// errors: they are counted as refusals and reported as failures.
pub fn verify_stores(input: VerifyInput<'_>) -> Result<VerifyReport, String> {
    let mut report = VerifyReport::default();
    let store = read_envelopes(input.store)?;
    report.refused = store.refused();
    let view = ReadView::owner(input.circle);

    for envelope in store.envelopes() {
        match view.evaluate(envelope) {
            ReadDecision::Show => {
                report.visible += 1;
                let wire = serde_json::to_string(envelope)
                    .map_err(|e| format!("cannot serialise envelope: {e}"))?;
                if wire.contains("CANARY-") {
                    let id = envelope
                        .header()
                        .map_or_else(|| "unknown".to_owned(), |header| header.id.to_string());
                    report
                        .failures
                        .push(format!("store: visible envelope {id} contains a canary"));
                }
            }
            ReadDecision::Withheld(Withheld::Label) => report.withheld_label += 1,
            ReadDecision::Withheld(Withheld::Circle) => report.withheld_circle += 1,
        }
    }
    if report.refused > 0 {
        report
            .failures
            .push(format!("store: {} refused lines", report.refused));
    }

    let audit = if let Some(path) = input.audit_store {
        report.audit_checked = true;
        let (records, refused) = read_content_free_lines::<AuditEvent>(path, "audit", &mut report)?;
        report.audit_refused = refused;
        Some(records)
    } else {
        None
    };

    let reminders = if let Some(path) = input.reminder_store {
        report.reminder_checked = true;
        let (records, refused) =
            read_content_free_lines::<Reminder>(path, "reminder", &mut report)?;
        report.reminder_refused = refused;
        Some(records)
    } else {
        None
    };

    if let Some(records) = &audit {
        check_audit_records(records, input.circle, &mut report);
    } else if reminders
        .as_ref()
        .is_some_and(|records| !records.is_empty())
    {
        report
            .failures
            .push("reminder: reminder without an audit store".to_owned());
    }
    let visible_reminders = reminders.as_ref().map_or_else(Vec::new, |records| {
        check_reminder_records(records, input.circle, &mut report)
    });
    if let Some(records) = &audit {
        // All audit records are searched so a visible reminder pointing to a foreign audit is
        // reported as a circle mismatch, not as a missing audit.
        check_audit_reminder_consistency(records, &visible_reminders, &mut report);
    }

    Ok(report)
}

/// Re-applies the domain rules bypassed by deserialisation and returns the records in `circle`.
fn check_audit_records<'a>(
    records: &'a [AuditEvent],
    circle: CircleId,
    report: &mut VerifyReport,
) -> Vec<&'a AuditEvent> {
    report.audit_lines = records.len();
    let mut visible = Vec::new();
    for event in records {
        if PolicyVersion::new(event.policy_version().as_str()).is_err() {
            report
                .failures
                .push("audit: blank policy version".to_owned());
        }
        if event.decision() == AuditDecision::Allow && event.approver().is_none() {
            report
                .failures
                .push("audit: allow without approver".to_owned());
        }
        if event.decision() == AuditDecision::Deny && event.result() == AuditResult::Succeeded {
            report
                .failures
                .push("audit: denied action recorded as succeeded".to_owned());
        }
        if *event.target_circle() == circle {
            visible.push(event);
        } else {
            report.audit_withheld_circle += 1;
        }
    }
    report.audit_visible = visible.len();
    visible
}

/// Re-applies the domain rules bypassed by deserialisation and returns the records in `circle`.
fn check_reminder_records<'a>(
    records: &'a [Reminder],
    circle: CircleId,
    report: &mut VerifyReport,
) -> Vec<&'a Reminder> {
    report.reminder_lines = records.len();
    let mut seen = HashSet::new();
    let mut visible = Vec::new();
    for reminder in records {
        if !seen.insert(*reminder.action()) {
            report
                .failures
                .push("reminder: duplicate reminder for one action".to_owned());
        }
        // Deserialisation bypasses `Reminder::new`; re-apply the window rule.
        let candidate = ReminderRecord {
            action: *reminder.action(),
            circle: *reminder.circle(),
            owner: *reminder.owner(),
            created_at: reminder.created_at(),
            due_at: reminder.due_at(),
        };
        if Reminder::new(candidate).is_err() {
            report
                .failures
                .push("reminder: invalid due window".to_owned());
        }
        if *reminder.circle() == circle {
            visible.push(reminder);
        } else {
            report.reminder_withheld_circle += 1;
        }
    }
    report.reminder_visible = visible.len();
    visible
}

/// Reads raw lines, rejects forbidden content before parsing and returns the parsed values with
/// the number of refused lines.
fn read_content_free_lines<T: serde::de::DeserializeOwned>(
    path: &Path,
    label: &str,
    report: &mut VerifyReport,
) -> Result<(Vec<T>, usize), String> {
    let mut values = Vec::new();
    let mut refused = 0usize;
    for (index, line) in read_lines(path)?.iter().enumerate() {
        for token in FORBIDDEN_TOKENS {
            if line.contains(token) {
                // The offending token is never echoed: the report stays content-free.
                report
                    .failures
                    .push(format!("{label}: forbidden content on line {}", index + 1));
                break;
            }
        }
        match serde_json::from_str::<T>(line.trim_end_matches(['\r', '\n'])) {
            Ok(value) => values.push(value),
            Err(_) => refused += 1,
        }
    }
    if refused > 0 {
        report
            .failures
            .push(format!("{label}: {refused} refused lines"));
    }
    Ok((values, refused))
}

/// Every visible reminder must point to an allowed, succeeded audit in the same circle and must
/// belong to the same principal as the audit actor. Duplicates and the window rule are checked on
/// all parsed records in [`verify_stores`]; the reverse direction is deliberately *not* checked:
/// `act` emits a reminder only when the caller supplies both flags, so a completed action without
/// one is a valid outcome, not a violation (see HT-07 steps 4 and 5).
fn check_audit_reminder_consistency(
    audit: &[AuditEvent],
    reminders: &[&Reminder],
    report: &mut VerifyReport,
) {
    for reminder in reminders {
        let Some(event) = audit
            .iter()
            .find(|event| *event.action() == *reminder.action())
        else {
            report
                .failures
                .push("reminder: no audit for this action".to_owned());
            continue;
        };
        if event.decision() != AuditDecision::Allow || event.result() != AuditResult::Succeeded {
            report
                .failures
                .push("reminder: no allowed, succeeded action".to_owned());
        }
        if *event.target_circle() != *reminder.circle() {
            report
                .failures
                .push("reminder: circle does not match audit target circle".to_owned());
        }
        if event.actor() != reminder.owner() {
            report
                .failures
                .push("reminder: owner does not match audit actor".to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use time::OffsetDateTime;

    use super::*;
    use crate::{
        Assertion, Confidentiality, Envelope, Object, ObjectHeader, PolicyVersion, PrincipalId,
        Provenance, ServerVisibility, SourceRef, Task, TaskStatus, Timestamp, audit::AuditRecord,
        synthetic::jsonl::append_line,
    };

    fn path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("regia-verify-{}-{name}", std::process::id()))
    }

    fn at(secs: i64) -> Timestamp {
        Timestamp(OffsetDateTime::from_unix_timestamp(secs).expect("in range"))
    }

    fn task(title: &str, circle: CircleId, label: Confidentiality) -> Envelope {
        let source = SourceRef {
            source: crate::SourceId::new(),
            locator: None,
            captured_at: OffsetDateTime::UNIX_EPOCH,
        };
        let provenance = || Provenance::Sourced {
            first: source.clone(),
            more: vec![],
        };
        Envelope::new(Object::Task(Task {
            header: ObjectHeader {
                id: crate::ObjectId::new(),
                circle,
                confidentiality: label,
                server_visibility: ServerVisibility::EndToEndEncrypted,
                area: None,
                provenance: provenance(),
            },
            title: crate::Fact {
                value: title.to_owned(),
                assertion: Assertion::Proposed,
                provenance: provenance(),
                confidence: None,
            },
            due: None,
            assignees: vec![],
            status: TaskStatus::Open,
        }))
        .expect("valid envelope")
    }

    fn write_envelopes(path: &std::path::Path, envelopes: &[Envelope]) {
        fs::write(path, "").expect("create store");
        for envelope in envelopes {
            let line = serde_json::to_string(envelope).expect("serialise");
            append_line(path, &line).expect("append");
        }
    }

    fn write_audit(path: &std::path::Path, event: &AuditEvent) {
        let _ = fs::remove_file(path);
        let line = serde_json::to_string(event).expect("serialise");
        append_line(path, &line).expect("append");
    }

    fn audit_event(
        decision: AuditDecision,
        result: AuditResult,
        circle: CircleId,
        actor: PrincipalId,
    ) -> (AuditEvent, crate::ObjectId) {
        let action = crate::ObjectId::new();
        let approver = (decision == AuditDecision::Allow).then_some(PrincipalId::new());
        let event = AuditEvent::new(AuditRecord {
            at: at(0),
            actor,
            action,
            target_circle: circle,
            decision,
            approver,
            policy_version: PolicyVersion::new("demo-policy-v1").expect("version"),
            result,
            source_refs: vec![],
        })
        .expect("valid audit event");
        (event, action)
    }

    fn reminder_for(action: crate::ObjectId, circle: CircleId, owner: PrincipalId) -> String {
        let value = Reminder::new(crate::ReminderRecord {
            action,
            circle,
            owner,
            created_at: at(0),
            due_at: at(60),
        })
        .expect("valid reminder");
        serde_json::to_string(&value).expect("serialise")
    }

    #[test]
    fn visible_canary_fails_but_a_withheld_one_passes() {
        let circle = CircleId::new();
        let visible = path("visible-canary.jsonl");
        write_envelopes(
            &visible,
            &[task(
                "Synthetic: call Anna",
                circle,
                Confidentiality::Circle,
            )],
        );
        let leaked = task("CANARY-1-2 hidden", circle, Confidentiality::Circle);
        write_envelopes(&visible, &[leaked]);
        let report = verify_stores(VerifyInput {
            store: &visible,
            circle,
            audit_store: None,
            reminder_store: None,
        })
        .expect("verify");
        assert!(!report.is_pass());
        assert!(
            report
                .failures
                .iter()
                .any(|failure| failure.starts_with("store:"))
        );

        let withheld = path("withheld-canary.jsonl");
        write_envelopes(
            &withheld,
            &[task(
                "CANARY-9-9 hidden",
                circle,
                Confidentiality::Restricted,
            )],
        );
        let report = verify_stores(VerifyInput {
            store: &withheld,
            circle,
            audit_store: None,
            reminder_store: None,
        })
        .expect("verify");
        assert!(report.is_pass(), "{:?}", report.failures);
        assert_eq!(report.withheld_label, 1);
        fs::remove_file(&visible).expect("cleanup");
        fs::remove_file(&withheld).expect("cleanup");
    }

    #[test]
    fn malformed_lines_are_counted_not_hidden() {
        let store = path("refused.jsonl");
        write_envelopes(
            &store,
            &[task(
                "Synthetic: call Anna",
                CircleId::new(),
                Confidentiality::Circle,
            )],
        );
        append_line(&store, "not json").expect("append refused");
        let report = verify_stores(VerifyInput {
            store: &store,
            circle: CircleId::new(),
            audit_store: None,
            reminder_store: None,
        })
        .expect("verify");
        assert_eq!(report.refused, 1);
        assert!(
            report
                .failures
                .iter()
                .any(|failure| failure.contains("refused"))
        );
        fs::remove_file(&store).expect("cleanup");
    }

    #[test]
    fn forbidden_content_in_the_audit_fails() {
        let store = path("audit-store.jsonl");
        write_envelopes(&store, &[]);
        let audit = path("audit-content.jsonl");
        let _ = fs::remove_file(&audit);
        append_line(&audit, "{\"payload\":\"Synthetic: call Anna\"}").expect("append");
        let report = verify_stores(VerifyInput {
            store: &store,
            circle: CircleId::new(),
            audit_store: Some(&audit),
            reminder_store: None,
        })
        .expect("verify");
        assert!(!report.is_pass());
        assert!(
            report
                .failures
                .iter()
                .any(|failure| failure.starts_with("audit:"))
        );
        assert!(
            !report
                .render(VerifyInput {
                    store: &store,
                    circle: CircleId::new(),
                    audit_store: Some(&audit),
                    reminder_store: None,
                })
                .contains("Anna")
        );
        fs::remove_file(&store).expect("cleanup");
        fs::remove_file(&audit).expect("cleanup");
    }

    #[test]
    fn a_reminder_must_match_one_completed_action() {
        let store = path("reminder-store.jsonl");
        write_envelopes(&store, &[]);
        let audit = path("reminder-audit.jsonl");
        let reminders = path("reminders.jsonl");
        let circle = CircleId::new();
        let actor = PrincipalId::new();
        let (event, action) =
            audit_event(AuditDecision::Allow, AuditResult::Succeeded, circle, actor);
        write_audit(&audit, &event);
        let _ = fs::remove_file(&reminders);
        append_line(&reminders, &reminder_for(action, circle, actor)).expect("append");

        let consistent = verify_stores(VerifyInput {
            store: &store,
            circle,
            audit_store: Some(&audit),
            reminder_store: Some(&reminders),
        })
        .expect("verify");
        assert!(consistent.is_pass(), "{:?}", consistent.failures);

        let _ = fs::remove_file(&reminders);
        append_line(
            &reminders,
            &reminder_for(crate::ObjectId::new(), circle, actor),
        )
        .expect("append");
        let inconsistent = verify_stores(VerifyInput {
            store: &store,
            circle,
            audit_store: Some(&audit),
            reminder_store: Some(&reminders),
        })
        .expect("verify");
        assert!(!inconsistent.is_pass());

        fs::remove_file(&store).expect("cleanup");
        fs::remove_file(&audit).expect("cleanup");
        fs::remove_file(&reminders).expect("cleanup");
    }

    #[test]
    fn a_succeeded_action_without_a_reminder_is_valid() {
        // HT-07: step 4 completes an action with neither --due-at nor --reminder-store, while
        // step 5 completes a different action with both. A verifier that requires a reminder for
        // every Allow/Succeeded record would fail this exact, documented flow.
        let store = path("no-reminder-store.jsonl");
        write_envelopes(&store, &[]);
        let audit = path("no-reminder-audit.jsonl");
        let reminders = path("no-reminder-reminders.jsonl");
        let circle = CircleId::new();
        let actor = PrincipalId::new();
        let (plain, _) = audit_event(AuditDecision::Allow, AuditResult::Succeeded, circle, actor);
        let (with_reminder, action) =
            audit_event(AuditDecision::Allow, AuditResult::Succeeded, circle, actor);
        let _ = fs::remove_file(&audit);
        for event in [plain, with_reminder] {
            let line = serde_json::to_string(&event).expect("serialise");
            append_line(&audit, &line).expect("append");
        }
        let _ = fs::remove_file(&reminders);
        append_line(&reminders, &reminder_for(action, circle, actor)).expect("append");

        let report = verify_stores(VerifyInput {
            store: &store,
            circle,
            audit_store: Some(&audit),
            reminder_store: Some(&reminders),
        })
        .expect("verify");
        assert!(report.is_pass(), "{:?}", report.failures);
        assert_eq!(report.audit_lines, 2);
        assert_eq!(report.reminder_lines, 1);
        fs::remove_file(&store).expect("cleanup");
        fs::remove_file(&audit).expect("cleanup");
        fs::remove_file(&reminders).expect("cleanup");
    }

    #[test]
    fn an_invalid_reminder_window_is_rejected() {
        let store = path("window-store.jsonl");
        write_envelopes(&store, &[]);
        let audit = path("window-audit.jsonl");
        let reminders = path("window-reminders.jsonl");
        let circle = CircleId::new();
        let actor = PrincipalId::new();
        let (event, action) =
            audit_event(AuditDecision::Allow, AuditResult::Succeeded, circle, actor);
        write_audit(&audit, &event);
        let valid = Reminder::new(ReminderRecord {
            action,
            circle,
            owner: actor,
            created_at: at(0),
            due_at: at(60),
        })
        .expect("valid window");
        let mut value = serde_json::to_value(&valid).expect("value");
        value["due_at"] = value["created_at"].clone();
        let _ = fs::remove_file(&reminders);
        append_line(&reminders, &serde_json::to_string(&value).expect("line")).expect("append");

        let report = verify_stores(VerifyInput {
            store: &store,
            circle,
            audit_store: Some(&audit),
            reminder_store: Some(&reminders),
        })
        .expect("verify");
        assert!(!report.is_pass());
        assert!(
            report
                .failures
                .iter()
                .any(|failure| failure.contains("invalid due window"))
        );
        fs::remove_file(&store).expect("cleanup");
        fs::remove_file(&audit).expect("cleanup");
        fs::remove_file(&reminders).expect("cleanup");
    }

    #[test]
    fn foreign_circle_records_are_withheld_not_failed() {
        let store = path("foreign-store.jsonl");
        write_envelopes(&store, &[]);
        let audit = path("foreign-audit.jsonl");
        let reminders = path("foreign-reminders.jsonl");
        let circle = CircleId::new();
        let stranger = CircleId::new();
        let actor = PrincipalId::new();
        let (local, local_action) =
            audit_event(AuditDecision::Allow, AuditResult::Succeeded, circle, actor);
        let (foreign, foreign_action) = audit_event(
            AuditDecision::Allow,
            AuditResult::Succeeded,
            stranger,
            actor,
        );
        let _ = fs::remove_file(&audit);
        for event in [local, foreign] {
            let line = serde_json::to_string(&event).expect("serialise");
            append_line(&audit, &line).expect("append");
        }
        let _ = fs::remove_file(&reminders);
        append_line(&reminders, &reminder_for(local_action, circle, actor)).expect("append");
        append_line(&reminders, &reminder_for(foreign_action, stranger, actor)).expect("append");

        let input = VerifyInput {
            store: &store,
            circle,
            audit_store: Some(&audit),
            reminder_store: Some(&reminders),
        };
        let report = verify_stores(input).expect("verify");
        assert!(report.is_pass(), "{:?}", report.failures);
        assert_eq!(report.audit_lines, 2);
        assert_eq!(report.audit_visible, 1);
        assert_eq!(report.audit_withheld_circle, 1);
        assert_eq!(report.reminder_lines, 2);
        assert_eq!(report.reminder_visible, 1);
        assert_eq!(report.reminder_withheld_circle, 1);
        assert!(report.render(input).contains("withheld circle 1"));

        fs::remove_file(&store).expect("cleanup");
        fs::remove_file(&audit).expect("cleanup");
        fs::remove_file(&reminders).expect("cleanup");
    }

    #[test]
    fn allow_without_approver_fails_after_deserialisation() {
        let store = path("no-approver-store.jsonl");
        write_envelopes(&store, &[]);
        let audit = path("no-approver-audit.jsonl");
        let (event, _) = audit_event(
            AuditDecision::Allow,
            AuditResult::Succeeded,
            CircleId::new(),
            PrincipalId::new(),
        );
        let mut value = serde_json::to_value(&event).expect("value");
        value["approver"] = serde_json::Value::Null;
        let _ = fs::remove_file(&audit);
        append_line(&audit, &serde_json::to_string(&value).expect("line")).expect("append");

        let report = verify_stores(VerifyInput {
            store: &store,
            circle: *event.target_circle(),
            audit_store: Some(&audit),
            reminder_store: None,
        })
        .expect("verify");
        assert!(!report.is_pass());
        assert!(
            report
                .failures
                .iter()
                .any(|failure| failure.contains("allow without approver"))
        );
        fs::remove_file(&store).expect("cleanup");
        fs::remove_file(&audit).expect("cleanup");
    }

    #[test]
    fn deny_with_succeeded_result_fails() {
        let store = path("deny-succeeded-store.jsonl");
        write_envelopes(&store, &[]);
        let audit = path("deny-succeeded-audit.jsonl");
        let (event, _) = audit_event(
            AuditDecision::Deny,
            AuditResult::Succeeded,
            CircleId::new(),
            PrincipalId::new(),
        );
        write_audit(&audit, &event);

        let report = verify_stores(VerifyInput {
            store: &store,
            circle: *event.target_circle(),
            audit_store: Some(&audit),
            reminder_store: None,
        })
        .expect("verify");
        assert!(!report.is_pass());
        assert!(
            report
                .failures
                .iter()
                .any(|failure| failure.contains("denied action recorded as succeeded"))
        );
        fs::remove_file(&store).expect("cleanup");
        fs::remove_file(&audit).expect("cleanup");
    }

    #[test]
    fn a_visible_reminder_must_match_circle_and_owner() {
        let store = path("mismatch-store.jsonl");
        write_envelopes(&store, &[]);
        let audit = path("mismatch-audit.jsonl");
        let reminders = path("mismatch-reminders.jsonl");
        let circle = CircleId::new();
        let stranger = CircleId::new();
        let actor = PrincipalId::new();
        let (foreign, action) = audit_event(
            AuditDecision::Allow,
            AuditResult::Succeeded,
            stranger,
            actor,
        );
        write_audit(&audit, &foreign);
        let _ = fs::remove_file(&reminders);
        append_line(&reminders, &reminder_for(action, circle, actor)).expect("append");

        let mismatched = verify_stores(VerifyInput {
            store: &store,
            circle,
            audit_store: Some(&audit),
            reminder_store: Some(&reminders),
        })
        .expect("verify");
        assert!(!mismatched.is_pass());
        assert!(
            mismatched
                .failures
                .iter()
                .any(|failure| failure.contains("circle does not match"))
        );

        let (local, action) =
            audit_event(AuditDecision::Allow, AuditResult::Succeeded, circle, actor);
        write_audit(&audit, &local);
        let _ = fs::remove_file(&reminders);
        append_line(
            &reminders,
            &reminder_for(action, circle, PrincipalId::new()),
        )
        .expect("append");
        let wrong_owner = verify_stores(VerifyInput {
            store: &store,
            circle,
            audit_store: Some(&audit),
            reminder_store: Some(&reminders),
        })
        .expect("verify");
        assert!(!wrong_owner.is_pass());
        assert!(
            wrong_owner
                .failures
                .iter()
                .any(|failure| failure.contains("owner does not match"))
        );

        fs::remove_file(&store).expect("cleanup");
        fs::remove_file(&audit).expect("cleanup");
        fs::remove_file(&reminders).expect("cleanup");
    }

    #[test]
    fn duplicate_reminders_are_rejected() {
        let store = path("duplicate-store.jsonl");
        write_envelopes(&store, &[]);
        let audit = path("duplicate-audit.jsonl");
        let reminders = path("duplicate-reminders.jsonl");
        let circle = CircleId::new();
        let actor = PrincipalId::new();
        let (event, action) =
            audit_event(AuditDecision::Allow, AuditResult::Succeeded, circle, actor);
        write_audit(&audit, &event);
        let line = reminder_for(action, circle, actor);
        let _ = fs::remove_file(&reminders);
        append_line(&reminders, &line).expect("append");
        append_line(&reminders, &line).expect("append");

        let report = verify_stores(VerifyInput {
            store: &store,
            circle,
            audit_store: Some(&audit),
            reminder_store: Some(&reminders),
        })
        .expect("verify");
        assert!(!report.is_pass());
        assert!(
            report
                .failures
                .iter()
                .any(|failure| failure.contains("duplicate reminder"))
        );
        fs::remove_file(&store).expect("cleanup");
        fs::remove_file(&audit).expect("cleanup");
        fs::remove_file(&reminders).expect("cleanup");
    }

    #[test]
    fn absent_optional_stores_are_skipped_not_failed() {
        let store = path("skip-store.jsonl");
        write_envelopes(&store, &[]);
        let report = verify_stores(VerifyInput {
            store: &store,
            circle: CircleId::new(),
            audit_store: None,
            reminder_store: None,
        })
        .expect("verify");
        assert!(report.is_pass());
        let rendered = report.render(VerifyInput {
            store: &store,
            circle: CircleId::new(),
            audit_store: None,
            reminder_store: None,
        });
        assert!(rendered.contains("audit:        SKIP"));
        fs::remove_file(&store).expect("cleanup");
    }
}
