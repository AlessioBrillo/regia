//! WFE-01 spike: workflow runtime engine (state machine + outbox)
//! against a simulated external service.

#![warn(missing_docs)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use regia_domain::{
    IdempotencyKey, TransitionContext, TransitionError, Workflow, WorkflowEvent, WorkflowState,
};
use serde::{Deserialize, Serialize};

/// Outcome of calling the simulated external service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceOutcome {
    /// Service accepted the execution successfully.
    Success,
    /// Service timed out with an ambiguous outcome (may have accepted).
    TimedOut,
    /// Service failed permanently.
    Failure,
    /// Service accepted a duplicate request (simulating double click).
    DuplicateSuccess,
}

/// Simulated external service that executes side effects idempotently.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ExternalSimulator {
    seen_keys: HashSet<String>,
    execution_counts: HashMap<String, usize>,
    forced_outcome: Option<ServiceOutcome>,
}

impl ExternalSimulator {
    /// Creates a new simulator.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Forces a specific outcome for subsequent calls.
    pub fn set_forced_outcome(&mut self, outcome: ServiceOutcome) {
        self.forced_outcome = Some(outcome);
    }

    /// Executes an external call with an idempotency key.
    pub fn execute(&mut self, key: &IdempotencyKey) -> ServiceOutcome {
        let s_key = key.as_str().to_owned();
        let count = self.execution_counts.entry(s_key.clone()).or_insert(0);
        *count += 1;

        if let Some(outcome) = self.forced_outcome {
            return outcome;
        }

        if self.seen_keys.insert(s_key) {
            ServiceOutcome::Success
        } else {
            ServiceOutcome::DuplicateSuccess
        }
    }

    /// Returns the number of times an effect was attempted for a key.
    #[must_use]
    pub fn effect_count(&self, key: &IdempotencyKey) -> usize {
        self.execution_counts
            .get(key.as_str())
            .copied()
            .unwrap_or(0)
    }
}

/// Persistent record in the transactional outbox.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OutboxRecord {
    /// Proposal ID / Workflow ID.
    pub workflow_id: String,
    /// Idempotency key for the side effect.
    pub idempotency_key: String,
    /// Whether the side effect has been dispatched.
    pub dispatched: bool,
}

/// Durable workflow engine runner managing snapshot persistence and outbox.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRunner {
    workflow: Workflow,
    outbox: Vec<OutboxRecord>,
}

impl WorkflowRunner {
    /// Wraps a workflow into a runner.
    #[must_use]
    pub fn new(workflow: Workflow) -> Self {
        let key = workflow.proposal().idempotency_key.as_str().to_owned();
        let wid = workflow.id().to_string();
        let outbox = vec![OutboxRecord {
            workflow_id: wid,
            idempotency_key: key,
            dispatched: false,
        }];
        Self { workflow, outbox }
    }

    /// Loads a runner from a JSON snapshot file (simulating disk storage).
    ///
    /// # Errors
    /// Returns an error if reading or deserializing fails.
    pub fn load_snapshot(path: impl AsRef<Path>) -> Result<Self, String> {
        let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&data).map_err(|e| e.to_string())
    }

    /// Saves the runner to a JSON snapshot file (simulating atomic disk write).
    ///
    /// # Errors
    /// Returns an error if serialization or writing fails.
    pub fn save_snapshot(&self, path: impl AsRef<Path>) -> Result<(), String> {
        if let Some(parent) = path.as_ref().parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let data = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, data).map_err(|e| e.to_string())
    }

    /// Advances the workflow state via a transition event.
    ///
    /// # Errors
    /// Returns [`TransitionError`] if the transition is invalid.
    pub fn transition(
        &mut self,
        event: &WorkflowEvent,
        ctx: &TransitionContext<'_>,
    ) -> Result<(), TransitionError> {
        self.workflow.transition(event, ctx)
    }

    /// Borrows the inner workflow.
    #[must_use]
    pub const fn workflow(&self) -> &Workflow {
        &self.workflow
    }

    /// Borrows mutably the inner workflow.
    pub fn workflow_mut(&mut self) -> &mut Workflow {
        &mut self.workflow
    }

    /// Borrows outbox records.
    #[must_use]
    pub fn outbox(&self) -> &[OutboxRecord] {
        &self.outbox
    }

    /// Executes the side effect if in `ExecutionStarted` and outbox is undispatched,
    /// interacting with the simulator.
    ///
    /// # Errors
    /// Returns an error string if state transition fails or context is no longer valid.
    pub fn run_side_effect(
        &mut self,
        simulator: &mut ExternalSimulator,
        ctx: &TransitionContext<'_>,
    ) -> Result<ServiceOutcome, String> {
        if self.workflow.state() != WorkflowState::ExecutionStarted {
            return Err(format!(
                "Cannot run side effect in state {:?}",
                self.workflow.state()
            ));
        }

        // Validate context before execution
        if ctx.now >= self.workflow.proposal().expires_at {
            return Err("Proposal expired".to_owned());
        }
        if self.workflow.policy_context_hash() != Some(ctx.policy_context_hash) {
            return Err("Policy context changed".to_owned());
        }
        if let Some(approval) = self.workflow.approval() {
            if ctx.now < approval.at || ctx.now >= approval.expires_at {
                return Err("Approval outside window".to_owned());
            }
            if approval.proposal_hash != *ctx.proposal_hash
                || approval.target_circle != self.workflow.proposal().target_circle
            {
                return Err("Stale approval".to_owned());
            }
        } else {
            return Err("Approval missing".to_owned());
        }

        let key = self.workflow.proposal().idempotency_key.clone();
        let outcome = simulator.execute(&key);

        for rec in &mut self.outbox {
            if rec.idempotency_key == key.as_str() {
                rec.dispatched = true;
            }
        }

        match outcome {
            ServiceOutcome::Success | ServiceOutcome::DuplicateSuccess => {
                self.workflow
                    .transition(&WorkflowEvent::Succeeded, ctx)
                    .map_err(|e| e.to_string())?;
                self.workflow
                    .transition(&WorkflowEvent::Reconciled, ctx)
                    .map_err(|e| e.to_string())?;
                self.workflow
                    .transition(&WorkflowEvent::Completed, ctx)
                    .map_err(|e| e.to_string())?;
            }
            ServiceOutcome::TimedOut => {
                self.workflow
                    .transition(&WorkflowEvent::TimedOut, ctx)
                    .map_err(|e| e.to_string())?;
            }
            ServiceOutcome::Failure => {
                self.workflow
                    .transition(&WorkflowEvent::Failed, ctx)
                    .map_err(|e| e.to_string())?;
                self.workflow
                    .transition(&WorkflowEvent::Reconciled, ctx)
                    .map_err(|e| e.to_string())?;
            }
        }

        Ok(outcome)
    }
}
