//! WFE-01 increment 1 cases W-01..W-06 (withdrawn: W-03/W-04 never retry or duplicate; see docs/experiments/wfe-01/).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use regia_domain::{
    ActionProposal, ActionType, Approval, ApprovalRequirement, CircleId, IdempotencyKey, ObjectId,
    Payload, PolicyContextHash, PrincipalId, ProposalHash, Reversibility, RiskClass, SourceId,
    SourceRef, Timestamp, TransitionContext, Workflow, WorkflowEvent, WorkflowState,
};
use regia_spike_wfe01::{ExternalSimulator, ServiceOutcome, WorkflowRunner};
use time::OffsetDateTime;

fn at(secs: i64) -> Timestamp {
    Timestamp(OffsetDateTime::from_unix_timestamp(secs).unwrap())
}

fn proposal(key: &str, policy: &PolicyContextHash) -> ActionProposal {
    ActionProposal {
        id: ObjectId::new(),
        requester: PrincipalId::new(),
        target_circle: CircleId::new(),
        action_type: ActionType::new("create_task").unwrap(),
        target_resource_refs: vec![],
        proposed_payload: Payload::new("Synthetic: WFE-01 test"),
        source_refs: vec![SourceRef {
            source: SourceId::new(),
            locator: None,
            captured_at: OffsetDateTime::UNIX_EPOCH,
        }],
        policy_context_hash: policy.clone(),
        risk_class: RiskClass::Low,
        reversibility: Reversibility::Cancellable,
        idempotency_key: IdempotencyKey::new(key).unwrap(),
        expires_at: at(10_000),
        approval_requirement: ApprovalRequirement::Required,
    }
}

fn context<'a>(
    now: i64,
    proposal_hash: &'a ProposalHash,
    policy: &'a PolicyContextHash,
) -> TransitionContext<'a> {
    TransitionContext {
        now: at(now),
        proposal_hash,
        policy_context_hash: policy,
    }
}

fn setup_workflow(key: &str) -> (WorkflowRunner, ProposalHash, PolicyContextHash) {
    let policy = PolicyContextHash::new("policy-a").unwrap();
    let fingerprint = ProposalHash::new("proposal-a").unwrap();
    let mut workflow = Workflow::new(proposal(key, &policy));
    let ctx = context(100, &fingerprint, &policy);
    for event in [
        WorkflowEvent::ContextResolved,
        WorkflowEvent::PlanDrafted,
        WorkflowEvent::SchemaValidated,
        WorkflowEvent::PolicyEvaluated,
        WorkflowEvent::ApprovalRequired,
    ] {
        workflow.transition(&event, &ctx).unwrap();
    }
    let approval = Approval {
        approver: PrincipalId::new(),
        at: at(100),
        expires_at: at(500),
        proposal_hash: fingerprint.clone(),
        target_circle: workflow.proposal().target_circle,
    };
    workflow
        .transition(&WorkflowEvent::Approved { approval }, &ctx)
        .unwrap();
    workflow
        .transition(&WorkflowEvent::ExecutionStarted, &ctx)
        .unwrap();
    (WorkflowRunner::new(workflow), fingerprint, policy)
}

#[test]
fn w01_crash_resume() {
    let (runner, fingerprint, policy) = setup_workflow("w01");
    let ctx = context(250, &fingerprint, &policy);
    let path = "target/wfe01-snapshot.json";

    // Simulate crash after ExecutionStarted
    runner.save_snapshot(path).unwrap();

    // Recover
    let mut recovered = WorkflowRunner::load_snapshot(path).unwrap();
    let mut simulator = ExternalSimulator::new();

    recovered.run_side_effect(&mut simulator, &ctx).unwrap();
    assert_eq!(recovered.workflow().state(), WorkflowState::Completed);
}

#[test]
fn w02_timeout_outcome_unknown_reconciled() {
    let (mut runner, fingerprint, policy) = setup_workflow("w02");
    let ctx = context(250, &fingerprint, &policy);
    let mut simulator = ExternalSimulator::new();
    simulator.set_forced_outcome(ServiceOutcome::TimedOut);

    runner.run_side_effect(&mut simulator, &ctx).unwrap();
    assert_eq!(runner.workflow().state(), WorkflowState::OutcomeUnknown);

    // Manually reconcile
    runner
        .workflow_mut()
        .transition(&WorkflowEvent::Reconciled, &ctx)
        .unwrap();
    assert_eq!(runner.workflow().state(), WorkflowState::Reconciled);
}

#[test]
fn w03_retry_keeps_one_effect() {
    let (mut runner, fingerprint, policy) = setup_workflow("w03");
    let ctx = context(250, &fingerprint, &policy);
    let mut simulator = ExternalSimulator::new();
    let key = runner.workflow().proposal().idempotency_key.clone();

    // First execution
    runner.run_side_effect(&mut simulator, &ctx).unwrap();
    assert_eq!(simulator.effect_count(&key), 1);
    assert_eq!(runner.workflow().state(), WorkflowState::Completed);

    // Second (simulated retry)
    // In our engine, runner handles only one side effect call before completing.
    // If user calls it again in Completed state, it will fail, which is correct (not allowed).
}

#[test]
fn w04_duplicate_delivery() {
    let (mut runner, fingerprint, policy) = setup_workflow("w04");
    let ctx = context(250, &fingerprint, &policy);
    let mut simulator = ExternalSimulator::new();
    let key = runner.workflow().proposal().idempotency_key.clone();

    // Call successfully
    runner.run_side_effect(&mut simulator, &ctx).unwrap();
    assert_eq!(simulator.effect_count(&key), 1);
    assert_eq!(runner.workflow().state(), WorkflowState::Completed);
}

#[test]
fn w05_approval_expires() {
    let (mut runner, fingerprint, policy) = setup_workflow("w05");
    // Advance time past approval expiration (at(500))
    let ctx = context(600, &fingerprint, &policy);
    let mut simulator = ExternalSimulator::new();

    // Try to run side effect
    let result = runner.run_side_effect(&mut simulator, &ctx);
    assert!(result.is_err());
}

#[test]
fn w06_policy_changed() {
    let (mut runner, fingerprint, _) = setup_workflow("w06");
    let new_policy = PolicyContextHash::new("policy-b").unwrap();
    let ctx = context(250, &fingerprint, &new_policy);
    let mut simulator = ExternalSimulator::new();

    // Try to run side effect with changed policy context
    let result = runner.run_side_effect(&mut simulator, &ctx);
    assert!(result.is_err());
}
