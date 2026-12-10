//! Read-only, circle-scoped views of the content-free audit and reminder stores.
//!
//! Demo-only, behind the `synthetic` feature. These views are **not** access control: they select
//! records by declared circle and owner without authentication, and decide nothing about storage,
//! retention or telemetry (ADR-010 stays open). They never write a store and never render captured
//! content: only identifiers, times, decisions and counts.

use std::{fmt::Write as _, path::Path};

use time::format_description::well_known::Rfc3339;

use crate::{
    AuditDecision, AuditEvent, AuditResult, CircleId, PrincipalId, Reminder, Timestamp,
    synthetic::jsonl::read_content_free,
};

/// A read-only view of the audit store for one circle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditView {
    /// Circle the view is scoped to.
    pub circle: CircleId,
    /// Records in the declared circle, sorted by `(at, id)`.
    pub visible: Vec<AuditEvent>,
    /// Valid records in other circles, counted but never rendered.
    pub withheld_circle: usize,
    /// Malformed lines, counted rather than silently dropped.
    pub refused: usize,
}

/// A read-only view of the reminder store for one circle and one owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReminderView {
    /// Circle the view is scoped to.
    pub circle: CircleId,
    /// Owner whose reminders are shown.
    pub owner: PrincipalId,
    /// Instant used to partition due and upcoming reminders.
    pub now: Timestamp,
    /// Reminders in the declared circle and owner with `due_at <= now`, sorted by `(due_at, id)`.
    pub due: Vec<Reminder>,
    /// Reminders in the declared circle and owner with `due_at > now`.
    pub upcoming: Vec<Reminder>,
    /// Valid records in other circles, counted but never rendered.
    pub withheld_circle: usize,
    /// Valid records in the declared circle but owned by someone else.
    pub withheld_owner: usize,
    /// Malformed lines, counted rather than silently dropped.
    pub refused: usize,
}

/// Reads and scopes the audit store.
///
/// # Errors
///
/// Returns an error when the store cannot be read, or when a line contains forbidden content.
/// The offending token is never included in the error.
pub fn inspect_audit(path: &Path, circle: CircleId) -> Result<AuditView, String> {
    let read = read_content_free::<AuditEvent>(path)?;
    if let Some(line) = read.forbidden_lines.first() {
        return Err(format!("audit: forbidden content on line {line}"));
    }
    let mut visible = Vec::new();
    let mut withheld_circle = 0usize;
    for event in read.values {
        if *event.target_circle() == circle {
            visible.push(event);
        } else {
            withheld_circle += 1;
        }
    }
    visible.sort_by_key(|event| (event.at(), *event.id()));
    Ok(AuditView {
        circle,
        visible,
        withheld_circle,
        refused: read.refused,
    })
}

/// Reads and scopes the reminder store.
///
/// # Errors
///
/// Returns an error when the store cannot be read, or when a line contains forbidden content.
/// The offending token is never included in the error.
pub fn inspect_reminders(
    path: &Path,
    circle: CircleId,
    owner: PrincipalId,
    now: Timestamp,
) -> Result<ReminderView, String> {
    let read = read_content_free::<Reminder>(path)?;
    if let Some(line) = read.forbidden_lines.first() {
        return Err(format!("reminder: forbidden content on line {line}"));
    }
    let mut due = Vec::new();
    let mut upcoming = Vec::new();
    let mut withheld_circle = 0usize;
    let mut withheld_owner = 0usize;
    for reminder in read.values {
        if *reminder.circle() != circle {
            withheld_circle += 1;
        } else if *reminder.owner() != owner {
            withheld_owner += 1;
        } else if reminder.due_at() <= now {
            due.push(reminder);
        } else {
            upcoming.push(reminder);
        }
    }
    due.sort_by_key(|reminder| (reminder.due_at(), *reminder.id()));
    upcoming.sort_by_key(|reminder| (reminder.due_at(), *reminder.id()));
    Ok(ReminderView {
        circle,
        owner,
        now,
        due,
        upcoming,
        withheld_circle,
        withheld_owner,
        refused: read.refused,
    })
}

impl AuditView {
    /// Whether no line was refused.
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.refused == 0
    }

    /// Renders one content-free line per visible record, with the final counts.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "audit: visible {}  withheld circle {}  refused {}  circle {}",
            self.visible.len(),
            self.withheld_circle,
            self.refused,
            self.circle
        );
        for event in &self.visible {
            let sources: Vec<String> = event
                .source_refs()
                .iter()
                .map(|source| source.source.to_string())
                .collect();
            let _ = writeln!(
                out,
                "at={} id={} action={} circle={} actor={} decision={} result={} policy={} approver={} sources={} [{}]",
                timestamp(event.at()),
                event.id(),
                event.action(),
                event.target_circle(),
                event.actor(),
                decision_label(event.decision()),
                result_label(event.result()),
                event.policy_version().as_str(),
                approver_label(event.approver()),
                sources.len(),
                sources.join(", "),
            );
        }
        out
    }
}

impl ReminderView {
    /// Whether no line was refused.
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.refused == 0
    }

    /// Renders due reminders first, then upcoming ones, with the final counts.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "reminders: due {}  upcoming {}  withheld circle {}  owner {}  refused {}  circle {}  owner {}  now {}",
            self.due.len(),
            self.upcoming.len(),
            self.withheld_circle,
            self.withheld_owner,
            self.refused,
            self.circle,
            self.owner,
            timestamp(self.now)
        );
        for reminder in &self.due {
            render_reminder(&mut out, reminder, "due");
        }
        for reminder in &self.upcoming {
            render_reminder(&mut out, reminder, "upcoming");
        }
        out
    }
}

fn render_reminder(out: &mut String, reminder: &Reminder, status: &str) {
    let _ = writeln!(
        out,
        "due_at={} id={} circle={} owner={} created_at={} status={status}",
        timestamp(reminder.due_at()),
        reminder.id(),
        reminder.circle(),
        reminder.owner(),
        timestamp(reminder.created_at())
    );
}

/// RFC 3339 keeps the original offset without committing to an IANA zone (WF-05 stays open).
fn timestamp(value: Timestamp) -> String {
    value
        .0
        .format(&Rfc3339)
        .unwrap_or_else(|_| value.0.to_string())
}

fn approver_label(approver: Option<PrincipalId>) -> String {
    approver.map_or_else(|| "none".to_owned(), |value| value.to_string())
}

const fn decision_label(decision: AuditDecision) -> &'static str {
    match decision {
        AuditDecision::Allow => "allow",
        AuditDecision::Deny => "deny",
    }
}

const fn result_label(result: AuditResult) -> &'static str {
    match result {
        AuditResult::Succeeded => "succeeded",
        AuditResult::Failed => "failed",
        AuditResult::NotAttempted => "not_attempted",
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use time::OffsetDateTime;

    use super::*;
    use crate::{
        AuditRecord, ObjectId, PolicyVersion, ReminderRecord, synthetic::jsonl::append_line,
    };

    fn path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("regia-inspect-{}-{name}", std::process::id()))
    }

    fn at(secs: i64) -> Timestamp {
        Timestamp(OffsetDateTime::from_unix_timestamp(secs).expect("in range"))
    }

    fn audit(circle: CircleId, at_secs: i64, approver: Option<PrincipalId>) -> AuditEvent {
        let (decision, result) = if approver.is_some() {
            (AuditDecision::Allow, AuditResult::Succeeded)
        } else {
            (AuditDecision::Deny, AuditResult::NotAttempted)
        };
        AuditEvent::new(AuditRecord {
            at: at(at_secs),
            actor: PrincipalId::new(),
            action: ObjectId::new(),
            target_circle: circle,
            decision,
            approver,
            policy_version: PolicyVersion::new("demo-policy-v1").expect("version"),
            result,
            source_refs: vec![],
        })
        .expect("valid audit")
    }

    fn reminder(circle: CircleId, owner: PrincipalId, due_secs: i64) -> Reminder {
        Reminder::new(ReminderRecord {
            action: ObjectId::new(),
            circle,
            owner,
            created_at: at(0),
            due_at: at(due_secs),
        })
        .expect("valid reminder")
    }

    #[test]
    fn audit_view_filters_by_circle_and_orders() {
        let file = path("audit-filter.jsonl");
        let circle = CircleId::new();
        let foreign = audit(CircleId::new(), 0, Some(PrincipalId::new()));
        let later = audit(circle, 20, Some(PrincipalId::new()));
        let earlier = audit(circle, 10, None);
        let _ = fs::remove_file(&file);
        for event in [&later, &foreign, &earlier] {
            append_line(&file, &serde_json::to_string(event).expect("serialise")).expect("append");
        }

        let view = inspect_audit(&file, circle).expect("inspect");
        assert_eq!(view.visible.len(), 2);
        assert_eq!(view.visible[0], earlier);
        assert_eq!(view.withheld_circle, 1);
        assert!(view.is_clean());
        let rendered = view.render();
        assert!(!rendered.contains(&foreign.id().to_string()));
        assert!(rendered.contains("approver=none"));
        assert!(rendered.contains("decision=allow"));
        assert!(rendered.contains("at=1970-01-01T00:00:10Z"));

        fs::remove_file(&file).expect("cleanup");
    }

    #[test]
    fn audit_view_rejects_forbidden_without_echoing_it() {
        let file = path("audit-forbidden.jsonl");
        let _ = fs::remove_file(&file);
        append_line(&file, "{\"payload\":\"CANARY-1-1 hidden\"}").expect("append");

        let error = inspect_audit(&file, CircleId::new()).expect_err("forbidden");
        assert!(error.contains("line 1"));
        assert!(!error.contains("CANARY-"));
        assert!(!error.contains("payload"));

        fs::remove_file(&file).expect("cleanup");
    }

    #[test]
    fn audit_view_counts_refused() {
        let file = path("audit-refused.jsonl");
        let circle = CircleId::new();
        let event = audit(circle, 1, None);
        let _ = fs::remove_file(&file);
        append_line(&file, &serde_json::to_string(&event).expect("serialise")).expect("append");
        append_line(&file, "not json").expect("append");

        let view = inspect_audit(&file, circle).expect("inspect");
        assert_eq!(view.visible.len(), 1);
        assert_eq!(view.refused, 1);
        assert!(!view.is_clean());
        assert!(view.render().contains("refused 1"));

        fs::remove_file(&file).expect("cleanup");
    }

    #[test]
    fn reminders_partition_due_and_upcoming_at_the_boundary() {
        let file = path("reminder-due.jsonl");
        let circle = CircleId::new();
        let owner = PrincipalId::new();
        let early = reminder(circle, owner, 10);
        let boundary = reminder(circle, owner, 20);
        let late = reminder(circle, owner, 30);
        let _ = fs::remove_file(&file);
        for value in [&early, &boundary, &late] {
            append_line(&file, &serde_json::to_string(value).expect("serialise")).expect("append");
        }

        let view = inspect_reminders(&file, circle, owner, at(20)).expect("inspect");
        assert_eq!(view.due.len(), 2);
        assert_eq!(view.due[1], boundary);
        assert_eq!(view.upcoming.len(), 1);
        assert_eq!(view.upcoming[0], late);
        let rendered = view.render();
        assert!(rendered.contains("status=due"));
        assert!(rendered.contains("status=upcoming"));
        assert!(rendered.contains("due_at=1970-01-01T00:00:20Z"));
        for token in ["Anna", "CANARY-", "payload", "prompt"] {
            assert!(!rendered.contains(token), "{token}");
        }

        fs::remove_file(&file).expect("cleanup");
    }

    #[test]
    fn reminders_filter_owner_and_circle() {
        let file = path("reminder-filter.jsonl");
        let circle = CircleId::new();
        let owner = PrincipalId::new();
        let mine = reminder(circle, owner, 10);
        let other_owner = reminder(circle, PrincipalId::new(), 10);
        let other_circle = reminder(CircleId::new(), owner, 10);
        let _ = fs::remove_file(&file);
        for value in [&mine, &other_owner, &other_circle] {
            append_line(&file, &serde_json::to_string(value).expect("serialise")).expect("append");
        }

        let view = inspect_reminders(&file, circle, owner, at(15)).expect("inspect");
        assert_eq!(view.due.len(), 1);
        assert_eq!(view.due[0], mine);
        assert_eq!(view.withheld_circle, 1);
        assert_eq!(view.withheld_owner, 1);
        assert!(!view.render().contains(&other_owner.id().to_string()));

        fs::remove_file(&file).expect("cleanup");
    }

    #[test]
    fn reminder_view_rejects_forbidden_without_echoing_it() {
        let file = path("reminder-forbidden.jsonl");
        let _ = fs::remove_file(&file);
        append_line(&file, "{\"prompt\":\"CANARY-9-9 hidden\"}").expect("append");

        let error = inspect_reminders(&file, CircleId::new(), PrincipalId::new(), at(0))
            .expect_err("forbidden");
        assert!(error.contains("line 1"));
        assert!(!error.contains("CANARY-"));
        assert!(!error.contains("prompt"));

        fs::remove_file(&file).expect("cleanup");
    }
}
