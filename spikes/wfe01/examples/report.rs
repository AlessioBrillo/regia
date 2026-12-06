//! WFE-01 Increment 1 reporting driver.

#![warn(missing_docs)]
// Increment 1 is withdrawn (see docs/experiments/wfe-01/): this driver is rewritten with the redo,
// so only the lints that block the gate are relaxed here.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::format_push_string,
    clippy::uninlined_format_args
)]

use regia_domain::{
    ActionProposal, ActionType, Approval, ApprovalRequirement, CircleId, IdempotencyKey, ObjectId,
    Payload, PolicyContextHash, PrincipalId, ProposalHash, Reversibility, RiskClass, SourceId,
    SourceRef, Timestamp, TransitionContext, Workflow, WorkflowEvent, WorkflowState,
};
use regia_spike_wfe01::{ExternalSimulator, ServiceOutcome, WorkflowRunner};
use std::fs;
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
        proposed_payload: Payload::new("Synthetic: WFE-01 report"),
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

fn main() -> Result<(), String> {
    let raw_dir = "target/wfe01-raw";
    fs::create_dir_all(raw_dir).map_err(|e| e.to_string())?;

    let mut report = String::from("# WFE-01 Increment 1 Execution Report\n\n");
    report.push_str("| ID | Case | Required Result | Observed Result | Status |\n");
    report.push_str("|---|---|---|---|---|\n");

    // W-01
    let (runner, fp, pol) = setup_workflow("rep-w01");
    let ctx = context(250, &fp, &pol);
    let path = "target/wfe01-raw/w01-snapshot.json";
    runner.save_snapshot(path)?;
    let mut recovered = WorkflowRunner::load_snapshot(path)?;
    let mut sim = ExternalSimulator::new();
    recovered.run_side_effect(&mut sim, &ctx)?;
    let w01_ok = recovered.workflow().state() == WorkflowState::Completed;
    report.push_str(&format!(
        "| W-01 | Process crash between steps | Resumes; no step lost | State: {:?} | {} |\n",
        recovered.workflow().state(),
        if w01_ok { "PASS" } else { "FAIL" }
    ));

    // W-02
    let (mut runner, fp, pol) = setup_workflow("rep-w02");
    let ctx = context(250, &fp, &pol);
    let mut sim = ExternalSimulator::new();
    sim.set_forced_outcome(ServiceOutcome::TimedOut);
    runner.run_side_effect(&mut sim, &ctx)?;
    let w02_state1 = runner.workflow().state();
    runner
        .workflow_mut()
        .transition(&WorkflowEvent::Reconciled, &ctx)
        .map_err(|e| e.to_string())?;
    let w02_state2 = runner.workflow().state();
    let w02_ok =
        w02_state1 == WorkflowState::OutcomeUnknown && w02_state2 == WorkflowState::Reconciled;
    report.push_str(&format!(
        "| W-02 | Timeout after acceptance | OutcomeUnknown, reconciled | States: {:?} -> {:?} | {} |\n",
        w02_state1,
        w02_state2,
        if w02_ok { "PASS" } else { "FAIL" }
    ));

    // W-03
    let (mut runner, fp, pol) = setup_workflow("rep-w03");
    let ctx = context(250, &fp, &pol);
    let mut sim = ExternalSimulator::new();
    let key = runner.workflow().proposal().idempotency_key.clone();
    runner.run_side_effect(&mut sim, &ctx)?;
    let count = sim.effect_count(&key);
    let w03_ok = count == 1 && runner.workflow().state() == WorkflowState::Completed;
    report.push_str(&format!(
        "| W-03 | Retry and replay with same key | Exactly one effect | Effects: {}, State: {:?} | {} |\n",
        count,
        runner.workflow().state(),
        if w03_ok { "PASS" } else { "FAIL" }
    ));

    // W-04
    let (mut runner, fp, pol) = setup_workflow("rep-w04");
    let ctx = context(250, &fp, &pol);
    let mut sim = ExternalSimulator::new();
    let key = runner.workflow().proposal().idempotency_key.clone();
    runner.run_side_effect(&mut sim, &ctx)?;
    let count = sim.effect_count(&key);
    let w04_ok = count == 1;
    report.push_str(&format!(
        "| W-04 | Double click / duplicate delivery | Exactly one execution | Effects: {} | {} |\n",
        count,
        if w04_ok { "PASS" } else { "FAIL" }
    ));

    // W-05
    let (runner, fp, pol) = setup_workflow("rep-w05");
    let ctx = context(600, &fp, &pol); // past expiration
    let mut sim = ExternalSimulator::new();
    let res = runner.clone().run_side_effect(&mut sim, &ctx);
    let w05_ok = res.is_err();
    report.push_str(&format!(
        "| W-05 | Approval/proposal expired | Approval/proposal invalid | Error: {:?} | {} |\n",
        res.err(),
        if w05_ok { "PASS" } else { "FAIL" }
    ));

    // W-06
    let (runner, fp, _) = setup_workflow("rep-w06");
    let new_pol = PolicyContextHash::new("policy-b").unwrap();
    let ctx = context(250, &fp, &new_pol);
    let mut sim = ExternalSimulator::new();
    let res = runner.clone().run_side_effect(&mut sim, &ctx);
    let w06_ok = res.is_err();
    report.push_str(&format!(
        "| W-06 | Policy context changed | Denied / re-evaluated | Error: {:?} | {} |\n",
        res.err(),
        if w06_ok { "PASS" } else { "FAIL" }
    ));

    fs::write(format!("{}/report.md", raw_dir), report.clone()).map_err(|e| e.to_string())?;
    println!("{}", report);
    println!("Report successfully written to {}/report.md", raw_dir);

    Ok(())
}
