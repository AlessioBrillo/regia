//! Content-free reminder records (report §5.1 WF-05, AR-07).
//!
//! A reminder states that a person must be nudged about one action at a given time. It carries
//! identifiers and times only: there is no field for a title, a payload, a prompt or a name, so a
//! caller cannot accidentally copy captured content into a reminder (AR-12). This is a data shape
//! and a pure emission rule, not a scheduler, a store or a policy decision: ADR-007 (workflow
//! runtime) and ADR-010 (telemetry and audit) remain open.
//!
//! [`Timestamp`] keeps the fixed UTC offset of the logical schema; the IANA zone question is
//! explicitly deferred to WF-05 (`ponytail:` in [`crate::entity::Timestamp`]) and is not changed
//! here.

use serde::{Deserialize, Serialize};

use crate::{
    audit::{AuditDecision, AuditResult},
    entity::Timestamp,
    id::{CircleId, ObjectId, PrincipalId},
    workflow::WorkflowState,
};

/// The requested due time is not after the creation time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("reminder due time must be after its creation time")]
pub struct InvalidReminderWindow;

/// The content-free facts a caller supplies to schedule a reminder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReminderRecord {
    /// Action the reminder refers to. Its identity becomes the reminder's identity.
    pub action: ObjectId,
    /// Circle the reminder is scoped to.
    pub circle: CircleId,
    /// Person who must be reminded.
    pub owner: PrincipalId,
    /// When the reminder was created.
    pub created_at: Timestamp,
    /// Earliest time at which the reminder is due.
    pub due_at: Timestamp,
}

/// An append-only reminder bound to exactly one action.
///
/// The record identity is the action identity: one completed action produces at most one reminder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "ReminderWire")]
pub struct Reminder {
    id: ObjectId,
    action: ObjectId,
    circle: CircleId,
    owner: PrincipalId,
    created_at: Timestamp,
    due_at: Timestamp,
}

/// The serialised shape of a [`Reminder`], re-checked like [`Reminder::new`] does.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReminderWire {
    id: ObjectId,
    action: ObjectId,
    circle: CircleId,
    owner: PrincipalId,
    created_at: Timestamp,
    due_at: Timestamp,
}

impl TryFrom<ReminderWire> for Reminder {
    type Error = InvalidReminderWindow;

    fn try_from(w: ReminderWire) -> Result<Self, InvalidReminderWindow> {
        let mut reminder = Self::new(ReminderRecord {
            action: w.action,
            circle: w.circle,
            owner: w.owner,
            created_at: w.created_at,
            due_at: w.due_at,
        })?;
        reminder.id = w.id;
        Ok(reminder)
    }
}

impl Reminder {
    /// Records a reminder. There is no update method: records are append-only.
    ///
    /// # Errors
    ///
    /// [`InvalidReminderWindow`] if `due_at` is not after `created_at`.
    pub fn new(record: ReminderRecord) -> Result<Self, InvalidReminderWindow> {
        let ReminderRecord {
            action,
            circle,
            owner,
            created_at,
            due_at,
        } = record;
        if due_at <= created_at {
            return Err(InvalidReminderWindow);
        }
        Ok(Self {
            id: action,
            action,
            circle,
            owner,
            created_at,
            due_at,
        })
    }

    /// Reminder identity, equal to the action identity.
    #[must_use]
    pub const fn id(&self) -> &ObjectId {
        &self.id
    }

    /// Action the reminder refers to.
    #[must_use]
    pub const fn action(&self) -> &ObjectId {
        &self.action
    }

    /// Circle the reminder is scoped to.
    #[must_use]
    pub const fn circle(&self) -> &CircleId {
        &self.circle
    }

    /// Person who must be reminded.
    #[must_use]
    pub const fn owner(&self) -> &PrincipalId {
        &self.owner
    }

    /// When the reminder was created.
    #[must_use]
    pub const fn created_at(&self) -> Timestamp {
        self.created_at
    }

    /// Earliest time at which the reminder is due.
    #[must_use]
    pub const fn due_at(&self) -> Timestamp {
        self.due_at
    }
}

/// Whether an action that reached this outcome should produce a reminder.
///
/// This is deterministic pre-authorisation logic, not a model decision and not a policy engine:
/// a denied or merely attempted action never schedules a reminder.
#[must_use]
pub const fn should_remind(
    decision: AuditDecision,
    result: AuditResult,
    state: WorkflowState,
) -> bool {
    matches!(decision, AuditDecision::Allow)
        && matches!(result, AuditResult::Succeeded)
        && matches!(state, WorkflowState::Completed)
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;

    use super::*;

    fn at(secs: i64) -> Timestamp {
        Timestamp(OffsetDateTime::from_unix_timestamp(secs).unwrap())
    }

    fn record() -> ReminderRecord {
        ReminderRecord {
            action: ObjectId::new(),
            circle: CircleId::new(),
            owner: PrincipalId::new(),
            created_at: at(0),
            due_at: at(60),
        }
    }

    #[test]
    fn record_has_no_content_fields() {
        let reminder = Reminder::new(record()).unwrap();
        let value = serde_json::to_value(&reminder).unwrap();
        for content_field in ["payload", "prompt", "text", "content", "name", "title"] {
            assert!(value.get(content_field).is_none(), "{content_field}");
        }
        assert!(
            !serde_json::to_string(&reminder)
                .unwrap()
                .contains("CANARY-")
        );
    }

    #[test]
    fn unknown_fields_with_content_are_rejected() {
        let mut value = serde_json::to_value(Reminder::new(record()).unwrap()).unwrap();
        value["payload"] = serde_json::json!("CANARY-9-9 hidden payload");
        assert!(serde_json::from_value::<Reminder>(value).is_err());
    }

    #[test]
    fn identity_is_the_action_identity() {
        let record = record();
        let action = record.action;
        let reminder = Reminder::new(record).unwrap();
        assert_eq!(reminder.id(), &action);
        assert_eq!(reminder.action(), &action);
    }

    #[test]
    fn invalid_window_is_unrepresentable() {
        let mut equal_window = record();
        equal_window.due_at = equal_window.created_at;
        assert_eq!(Reminder::new(equal_window), Err(InvalidReminderWindow));
        let mut past_window = record();
        past_window.due_at = at(-1);
        assert!(Reminder::new(past_window).is_err());
        let mut value = serde_json::to_value(Reminder::new(record()).unwrap()).unwrap();
        value["due_at"] = value["created_at"].clone();
        assert!(serde_json::from_value::<Reminder>(value).is_err());
    }

    #[test]
    fn json_roundtrip() {
        let reminder = Reminder::new(record()).unwrap();
        let json = serde_json::to_string(&reminder).unwrap();
        assert_eq!(reminder, serde_json::from_str::<Reminder>(&json).unwrap());
    }

    #[test]
    fn only_a_completed_allowed_action_is_due() {
        use AuditDecision::{Allow, Deny};
        use AuditResult::{NotAttempted, Succeeded};
        use WorkflowState::{Completed, Denied, ExecutionStarted, Succeeded as StateSucceeded};

        assert!(should_remind(Allow, Succeeded, Completed));
        assert!(!should_remind(Deny, NotAttempted, Denied));
        assert!(!should_remind(Allow, NotAttempted, ExecutionStarted));
        assert!(!should_remind(Allow, Succeeded, StateSucceeded));
    }
}
