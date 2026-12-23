//! Regia domain core.
//!
//! Only decisions the technical report marks as already taken (§14.1) live here:
//! stable typed identities, confidentiality labels, an explicit server-visibility
//! declaration per object, first-class provenance, area assignment (independent of circles)
//! and content-free reminder records, plus the logical entity schema v0
//! ([`Envelope`]): a wire contract, *not* a storage decision (ADR-002/003).
//! Sync and cryptography are deliberately absent from the production API: they are open ADRs.
//! The policy engine (ADR-005, accepted as a Cedar trial) is not wired into this crate either. The `synthetic` feature adds demo-only SHA-256 fingerprints for the `act`
//! example; it is not a product contract.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod audit;
pub mod capture;
pub mod entity;
pub mod envelope;
/// Demo-only fingerprints for the `act` example. Feature `synthetic`; never a production contract.
#[cfg(feature = "synthetic")]
pub mod fingerprint;
pub mod id;
pub mod label;
pub mod object;
pub mod provenance;
pub mod reminder;
/// Deterministic synthetic datasets (DAT-01). Feature `synthetic`; never a production dependency.
#[cfg(feature = "synthetic")]
pub mod synthetic;
pub mod view;
pub mod visibility;
pub mod workflow;

pub use audit::{
    AuditDecision, AuditEvent, AuditRecord, AuditResult, BlankPolicyVersion, MissingApprover,
    PolicyVersion,
};
pub use entity::{
    Area, Circle, DateRole, DatedValue, Document, Event, Membership, Person, Repeat, RepeatUnit,
    Role, Source, SourceKind, Task, TaskStatus, Timestamp,
};
pub use envelope::{Envelope, Object, SCHEMA_VERSION, SchemaError};
#[cfg(feature = "synthetic")]
pub use fingerprint::{FingerprintError, policy_context_fingerprint, proposal_fingerprint};
pub use id::{AreaId, CircleId, DeviceId, IdError, ObjectId, PersonId, PrincipalId, SourceId};
pub use label::{Confidentiality, UnknownLabel};
pub use object::ObjectHeader;
pub use provenance::{
    Assertion, Confidence, ConfidenceOutOfRange, Fact, Locator, Provenance, SourceRef,
    UnsourcedReason,
};
pub use reminder::{InvalidReminderWindow, Reminder, ReminderRecord, should_remind};
pub use view::{ReadDecision, ReadView, Withheld};
pub use visibility::{ServerVisibility, UnknownVisibility};
pub use workflow::{
    ActionProposal, ActionType, Approval, ApprovalRequirement, BlankValue, IdempotencyKey, Payload,
    PolicyContextHash, ProposalHash, Reversibility, RiskClass, TransitionContext, TransitionError,
    Workflow, WorkflowEvent, WorkflowState,
};
