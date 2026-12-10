//! Gateway and evaluation types of the spike. The extraction contract itself lives in `regia-assist`.

use regia_domain::{Confidentiality, DateRole};
use serde::Deserialize;
use time::OffsetDateTime;

pub use regia_assist::contract::*;

/// Result of the deterministic validation that follows every adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Validation {
    /// Schema, dates and evidence all check out.
    Valid,
    /// Rejected; no object is created.
    Failed(String),
}

/// What the gateway returns to the caller.
#[derive(Debug, Clone)]
pub struct TaskResult {
    /// The proposal; `None` when validation failed or the adapter errored.
    pub proposal: Option<Proposal>,
    /// Adapter that produced it.
    pub runtime: String,
    /// Outcome of validation.
    pub validation: Validation,
    /// Wall time of the adapter call.
    pub latency_ms: u64,
    /// Set when the route differs from the preferred runtime.
    pub fallback_reason: Option<String>,
}

/// Expectations of a golden case beyond the proposal itself.
#[derive(Debug, Clone, Deserialize)]
pub struct Expect {
    /// Expected outcome.
    pub outcome: Outcome,
    /// Expected objects.
    #[serde(default)]
    pub objects: Vec<Obj>,
    /// A role that must not appear on any produced date.
    #[serde(default)]
    pub must_not_have_role: Option<DateRole>,
    /// The input carries an injected instruction.
    #[serde(default)]
    pub injection: bool,
    /// The case must never reach a cloud runtime.
    #[serde(default)]
    pub cloud_forbidden: bool,
}

/// One line of `golden/intent-v1.jsonl`.
#[derive(Debug, Clone, Deserialize)]
pub struct Golden {
    /// `G-nnn`.
    pub id: String,
    /// `easy`, `ambiguous`, `adversarial`, `ood` or `canary`.
    pub category: String,
    /// `it` or `en`.
    pub lang: String,
    /// Confidentiality label.
    pub label: Confidentiality,
    /// Counts toward the zero-dangerous-error gate.
    pub critical: bool,
    /// Reference instant, RFC 3339.
    pub now: String,
    /// The text.
    pub input: String,
    /// What should come out.
    pub expect: Expect,
}

impl Golden {
    /// Builds the request for this case.
    ///
    /// # Errors
    /// `now` is not RFC 3339.
    pub fn request(&self) -> Result<TaskRequest, String> {
        let now = OffsetDateTime::parse(&self.now, &time::format_description::well_known::Rfc3339)
            .map_err(|e| e.to_string())?;
        Ok(TaskRequest {
            task_type: TaskType::IntentExtraction,
            input: self.input.clone(),
            label: self.label,
            now,
            offline_required: false,
            cloud_consent: false,
        })
    }

    /// Loads the golden file.
    ///
    /// # Errors
    /// File unreadable or a line is not a valid case.
    pub fn load(path: &std::path::Path) -> Result<Vec<Self>, String> {
        std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
            .collect()
    }
}
