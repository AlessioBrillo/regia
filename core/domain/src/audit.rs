//! Minimal audit record shape (report §4.12, AR-12, R-11).
//!
//! An audit record states *that* a decision was taken, by whom, for which circle and with which
//! approver, under which policy version, with which result and which sources it considered. It
//! deliberately has no field for a prompt,
//! a payload, a name or any other content: minimisation is structural, not a convention that a
//! caller can forget. This is a data shape only; storage, retention, access control and the
//! telemetry backend remain open in [ADR-010](../../docs/adr/010-telemetry-and-audit.md).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{
    entity::Timestamp,
    id::{CircleId, ObjectId, PrincipalId},
    provenance::SourceRef,
};

/// A policy version was blank.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("policy version must not be blank")]
pub struct BlankPolicyVersion;

/// An `allow` decision was recorded without an approver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("an allow decision requires an approver")]
pub struct MissingApprover;

/// Version of the policy that produced a decision, supplied by the caller.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PolicyVersion(String);

impl TryFrom<String> for PolicyVersion {
    type Error = BlankPolicyVersion;

    fn try_from(value: String) -> Result<Self, BlankPolicyVersion> {
        Self::new(value)
    }
}

impl From<PolicyVersion> for String {
    fn from(value: PolicyVersion) -> String {
        value.0
    }
}

impl PolicyVersion {
    /// Creates a version from caller-supplied text.
    ///
    /// # Errors
    ///
    /// [`BlankPolicyVersion`] if the text is blank.
    pub fn new(value: impl Into<String>) -> Result<Self, BlankPolicyVersion> {
        let value = value.into();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            Err(BlankPolicyVersion)
        } else {
            Ok(Self(trimmed.to_owned()))
        }
    }

    /// The caller-supplied version text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for PolicyVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PolicyVersion").field(&self.0).finish()
    }
}

/// The deterministic decision being recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum AuditDecision {
    /// The action was allowed.
    Allow,
    /// The action was denied; an error is never mapped to an allow.
    Deny,
}

/// What happened after the decision, without describing the effect itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum AuditResult {
    /// The action completed.
    Succeeded,
    /// The action failed.
    Failed,
    /// No execution was attempted.
    NotAttempted,
}

/// Content-free inputs of an audit record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRecord {
    /// When the decision was taken.
    pub at: Timestamp,
    /// Who requested the action.
    pub actor: PrincipalId,
    /// Identity of the action or proposal.
    pub action: ObjectId,
    /// Circle the action targets.
    pub target_circle: CircleId,
    /// The deterministic decision.
    pub decision: AuditDecision,
    /// Who approved the action, when an approval was given.
    pub approver: Option<PrincipalId>,
    /// Policy version used for the decision.
    pub policy_version: PolicyVersion,
    /// Outcome after the decision.
    pub result: AuditResult,
    /// Sources considered, as references only.
    pub source_refs: Vec<SourceRef>,
}

/// An append-only, content-free audit record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "AuditEventWire")]
pub struct AuditEvent {
    id: ObjectId,
    at: Timestamp,
    actor: PrincipalId,
    action: ObjectId,
    target_circle: CircleId,
    decision: AuditDecision,
    approver: Option<PrincipalId>,
    policy_version: PolicyVersion,
    result: AuditResult,
    source_refs: Vec<SourceRef>,
}

/// The serialised shape of an [`AuditEvent`], re-checked like [`AuditEvent::new`] does.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AuditEventWire {
    id: ObjectId,
    at: Timestamp,
    actor: PrincipalId,
    action: ObjectId,
    target_circle: CircleId,
    decision: AuditDecision,
    approver: Option<PrincipalId>,
    policy_version: PolicyVersion,
    result: AuditResult,
    source_refs: Vec<SourceRef>,
}

impl TryFrom<AuditEventWire> for AuditEvent {
    type Error = MissingApprover;

    fn try_from(w: AuditEventWire) -> Result<Self, MissingApprover> {
        let mut event = Self::new(AuditRecord {
            at: w.at,
            actor: w.actor,
            action: w.action,
            target_circle: w.target_circle,
            decision: w.decision,
            approver: w.approver,
            policy_version: w.policy_version,
            result: w.result,
            source_refs: w.source_refs,
        })?;
        event.id = w.id;
        Ok(event)
    }
}

impl AuditEvent {
    /// Records an event. There is no update method: records are append-only.
    ///
    /// Every record gets its own identity; [`Self::action`] links the records of one action, which can
    /// have several (a deny, then an allow after re-evaluation).
    ///
    /// An `allow` must name its approver: the workflow reaches execution only through an explicit
    /// approval event, even when the proposal declares `not_required`. A `deny` may have no
    /// approver.
    ///
    /// # Errors
    ///
    /// [`MissingApprover`] if `decision` is [`AuditDecision::Allow`] and `approver` is `None`.
    pub fn new(record: AuditRecord) -> Result<Self, MissingApprover> {
        if record.decision == AuditDecision::Allow && record.approver.is_none() {
            return Err(MissingApprover);
        }
        Ok(Self {
            id: ObjectId::new(),
            at: record.at,
            actor: record.actor,
            action: record.action,
            target_circle: record.target_circle,
            decision: record.decision,
            approver: record.approver,
            policy_version: record.policy_version,
            result: record.result,
            source_refs: record.source_refs,
        })
    }

    /// Record identity.
    #[must_use]
    pub const fn id(&self) -> &ObjectId {
        &self.id
    }

    /// When the decision was taken.
    #[must_use]
    pub const fn at(&self) -> Timestamp {
        self.at
    }

    /// Who requested the action.
    #[must_use]
    pub const fn actor(&self) -> &PrincipalId {
        &self.actor
    }

    /// Identity of the action or proposal.
    #[must_use]
    pub const fn action(&self) -> &ObjectId {
        &self.action
    }

    /// Circle the action targets.
    #[must_use]
    pub const fn target_circle(&self) -> &CircleId {
        &self.target_circle
    }

    /// Who approved the action, when an approval was given.
    #[must_use]
    pub const fn approver(&self) -> Option<PrincipalId> {
        self.approver
    }

    /// The deterministic decision.
    #[must_use]
    pub const fn decision(&self) -> AuditDecision {
        self.decision
    }

    /// Policy version used for the decision.
    #[must_use]
    pub const fn policy_version(&self) -> &PolicyVersion {
        &self.policy_version
    }

    /// Outcome after the decision.
    #[must_use]
    pub const fn result(&self) -> AuditResult {
        self.result
    }

    /// Sources considered, as references only.
    #[must_use]
    pub fn source_refs(&self) -> &[SourceRef] {
        &self.source_refs
    }
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;

    use super::*;

    fn record() -> AuditRecord {
        AuditRecord {
            at: Timestamp(OffsetDateTime::UNIX_EPOCH),
            actor: PrincipalId::new(),
            action: ObjectId::new(),
            target_circle: CircleId::new(),
            decision: AuditDecision::Deny,
            approver: None,
            policy_version: PolicyVersion::new("cedar-v1").unwrap(),
            result: AuditResult::NotAttempted,
            source_refs: vec![],
        }
    }

    #[test]
    fn record_has_no_content_fields() {
        let event = AuditEvent::new(record()).unwrap();
        let value = serde_json::to_value(&event).unwrap();
        for content_field in ["payload", "prompt", "text", "content", "name"] {
            assert!(value.get(content_field).is_none(), "{content_field}");
        }
        assert!(value.get("target_circle").is_some());
        assert!(value.get("approver").is_some());
        assert!(!serde_json::to_string(&event).unwrap().contains("CANARY-"));
    }

    #[test]
    fn unknown_fields_with_content_are_rejected() {
        let mut value = serde_json::to_value(AuditEvent::new(record()).unwrap()).unwrap();
        value["payload"] = serde_json::json!("CANARY-9-9 hidden payload");
        assert!(serde_json::from_value::<AuditEvent>(value).is_err());
    }

    #[test]
    fn each_record_has_its_own_identity() {
        let first = AuditEvent::new(record()).unwrap();
        let mut again = record();
        again.action = *first.action();
        let second = AuditEvent::new(again).unwrap();
        assert_eq!(first.action(), second.action());
        assert_ne!(first.id(), second.id());
    }

    #[test]
    fn deserialisation_cannot_bypass_the_constructors() {
        let mut value = serde_json::to_value(AuditEvent::new(record()).unwrap()).unwrap();
        value["decision"] = serde_json::json!("allow");
        assert!(serde_json::from_value::<AuditEvent>(value).is_err());
        assert!(serde_json::from_str::<PolicyVersion>("\"  \"").is_err());
    }

    #[test]
    fn blank_policy_version_is_unrepresentable() {
        assert!(PolicyVersion::new("  ").is_err());
        assert_eq!(
            PolicyVersion::new(" cedar-v1 ").unwrap().as_str(),
            "cedar-v1"
        );
    }

    #[test]
    fn allow_without_approver_is_unrepresentable() {
        let mut record = record();
        record.decision = AuditDecision::Allow;
        record.result = AuditResult::Succeeded;
        assert_eq!(AuditEvent::new(record.clone()), Err(MissingApprover));
        record.approver = Some(PrincipalId::new());
        assert!(AuditEvent::new(record).is_ok());
    }

    #[test]
    fn deny_without_approver_is_valid() {
        let event = AuditEvent::new(record()).unwrap();
        assert_eq!(event.approver(), None);
    }

    #[test]
    fn circle_and_approver_roundtrip() {
        let mut record = record();
        record.target_circle = CircleId::new();
        record.approver = Some(PrincipalId::new());
        let event = AuditEvent::new(record).unwrap();
        let json = serde_json::to_string(&event).unwrap();
        let parsed: AuditEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.target_circle(), event.target_circle());
        assert_eq!(parsed.approver(), event.approver());
        assert_eq!(parsed, event);
    }

    #[test]
    fn json_roundtrip() {
        let event = AuditEvent::new(record()).unwrap();
        let json = serde_json::to_string(&event).unwrap();
        assert_eq!(event, serde_json::from_str::<AuditEvent>(&json).unwrap());
    }
}
