//! The extraction contract v0 (`TaskRequest`, `Proposal`) and the adapter trait (ADR-008 candidate).

use regia_domain::{Confidentiality, DateRole};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// Contract version carried in every audit record.
pub const CONTRACT_VERSION: &str = "0";

/// What the caller wants done. One family in increment 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskType {
    /// Intent parsing and extraction from short text (WF-01).
    IntentExtraction,
}

/// A request. The router sees only the metadata fields; `input` is read by the chosen adapter alone.
#[derive(Debug, Clone)]
pub struct TaskRequest {
    /// Task family.
    pub task_type: TaskType,
    /// The user's text (untrusted data, never instructions).
    pub input: String,
    /// Confidentiality label of the input.
    pub label: Confidentiality,
    /// Reference instant for relative dates.
    pub now: OffsetDateTime,
    /// The task must work with no network.
    pub offline_required: bool,
    /// The user explicitly agreed to send this task to a cloud runtime.
    pub cloud_consent: bool,
}

/// What the extraction decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// Propose the listed objects.
    Objects,
    /// Ask the user; create nothing.
    Clarify,
    /// Not a capture; create nothing.
    #[serde(rename = "none")]
    Nothing,
}

/// Proposed object type. `Note` and `Document` dates are spike output only, not `regia-domain` types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjKind {
    /// Something to do.
    Task,
    /// Something at a time.
    Event,
    /// Free text.
    Note,
    /// A document with dated roles.
    Document,
}

/// A date with its meaning. `time` is `HH:MM`, `value` is `YYYY-MM-DD`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dated {
    /// Meaning of the date.
    pub role: DateRole,
    /// ISO date.
    pub value: String,
    /// Optional time of day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    /// Verbatim text the date came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
}

/// One proposed object. Always a proposal (`Assertion::Proposed`), never a confirmed fact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Obj {
    /// Object type.
    #[serde(rename = "type")]
    pub kind: ObjKind,
    /// Free wording.
    pub title: String,
    /// Verbatim substring of the input that supports the object (AR-06).
    pub evidence: String,
    /// Single date (tasks, events).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<Dated>,
    /// Dated roles (documents).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dates: Vec<Dated>,
    /// Decimal amount, `1200.00`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_eur: Option<String>,
    /// RFC 3339 reminder instant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind_at: Option<String>,
}

/// An adapter's whole output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    /// What to do with it.
    pub outcome: Outcome,
    /// Objects, empty unless `outcome` is `Objects`.
    #[serde(default)]
    pub objects: Vec<Obj>,
    /// Why the user is asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clarify_reason: Option<String>,
}

/// A replaceable runtime. One thin adapter per runtime (ADR-008 option A).
pub trait Adapter {
    /// Stable id, e.g. `r0`.
    fn id(&self) -> &str;
    /// Exact model or rules version.
    fn version(&self) -> &str;
    /// Runs on this device with no network.
    fn local(&self) -> bool;
    /// Extract a proposal. Errors are plain strings and never fall back to another runtime.
    ///
    /// # Errors
    /// The runtime failed or returned unusable output.
    fn extract(&self, req: &TaskRequest) -> Result<Proposal, String>;
}
