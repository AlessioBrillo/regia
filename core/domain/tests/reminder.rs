//! Contract suite for the reminder data shape and its emission rule (WF-05).
//!
//! This checks the wiring of a type the report already fixes and the deterministic rule that
//! gates emission. It is not a scheduler, a store, a policy engine or a workflow runtime:
//! ADR-007 and ADR-010 remain open.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use regia_domain::{
    Approval, AuditDecision, AuditResult, CircleId, PolicyContextHash, PrincipalId, ProposalHash,
    Reminder, ReminderRecord, Reversibility, RiskClass, Timestamp, TransitionContext, Workflow,
    WorkflowEvent, WorkflowState, should_remind,
    synthetic::{ActionDraft, capture_text_in_circle, propose_action_for_task},
};
use time::OffsetDateTime;

fn at(secs: i64) -> Timestamp {
    Timestamp(OffsetDateTime::from_unix_timestamp(secs).unwrap())
}

fn prepared() -> (
    Workflow,
    PolicyContextHash,
    ProposalHash,
    PrincipalId,
    CircleId,
) {
    let task =
        capture_text_in_circle("Synthetic: call Anna tomorrow", CircleId::new(), at(0)).unwrap();
    let requester = PrincipalId::new();
    let proposal = propose_action_for_task(
        &task,
        requester,
        ActionDraft {
            action_type: "create_task",
            policy_context_hash: "policy-a",
            idempotency_key: "idem-1",
            risk_class: RiskClass::Low,
            reversibility: Reversibility::Cancellable,
            expires_at: at(100),
        },
    )
    .unwrap();
    let policy = PolicyContextHash::new("policy-a").unwrap();
    let fingerprint = ProposalHash::new("proposal-a").unwrap();
    (
        Workflow::new(proposal),
        policy,
        fingerprint,
        requester,
        task.header.circle,
    )
}

fn ctx<'a>(policy: &'a PolicyContextHash, fingerprint: &'a ProposalHash) -> TransitionContext<'a> {
    TransitionContext {
        now: at(10),
        proposal_hash: fingerprint,
        policy_context_hash: policy,
    }
}

fn evaluate(workflow: &mut Workflow, context: &TransitionContext<'_>) {
    for event in [
        WorkflowEvent::ContextResolved,
        WorkflowEvent::PlanDrafted,
        WorkflowEvent::SchemaValidated,
        WorkflowEvent::PolicyEvaluated,
    ] {
        workflow.transition(&event, context).unwrap();
    }
}

fn approve_and_complete(
    workflow: &mut Workflow,
    context: &TransitionContext<'_>,
    circle: CircleId,
) {
    workflow
        .transition(&WorkflowEvent::ApprovalRequired, context)
        .unwrap();
    let approval = Approval {
        approver: PrincipalId::new(),
        at: at(10),
        expires_at: at(50),
        proposal_hash: context.proposal_hash.clone(),
        target_circle: circle,
    };
    workflow
        .transition(&WorkflowEvent::Approved { approval }, context)
        .unwrap();
    workflow
        .transition(&WorkflowEvent::ExecutionStarted, context)
        .unwrap();
    workflow
        .transition(&WorkflowEvent::Succeeded, context)
        .unwrap();
    workflow
        .transition(&WorkflowEvent::Reconciled, context)
        .unwrap();
    workflow
        .transition(&WorkflowEvent::Completed, context)
        .unwrap();
}

#[test]
fn completed_allowed_action_gets_a_content_free_reminder() {
    let (mut workflow, policy, fingerprint, requester, circle) = prepared();
    let context = ctx(&policy, &fingerprint);
    evaluate(&mut workflow, &context);
    approve_and_complete(&mut workflow, &context, circle);
    assert_eq!(workflow.state(), WorkflowState::Completed);
    assert!(should_remind(
        AuditDecision::Allow,
        AuditResult::Succeeded,
        workflow.state()
    ));

    let action = *workflow.id();
    let reminder = Reminder::new(ReminderRecord {
        action,
        circle,
        owner: requester,
        created_at: at(10),
        due_at: at(600),
    })
    .unwrap();
    let json = serde_json::to_string(&reminder).unwrap();
    assert!(!json.contains("Anna"));
    assert!(!json.contains("CANARY-"));
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    for content_field in ["payload", "prompt", "text", "content", "name", "title"] {
        assert!(value.get(content_field).is_none(), "{content_field}");
    }
    assert_eq!(reminder.id(), &action);
    assert_eq!(reminder.action(), &action);
    assert_eq!(reminder.circle(), &circle);
    assert_eq!(reminder.owner(), &requester);
    assert_eq!(reminder.created_at(), at(10));
    assert_eq!(reminder.due_at(), at(600));
}

#[test]
fn denied_action_never_schedules_a_reminder() {
    let (mut workflow, policy, fingerprint, _requester, _circle) = prepared();
    let context = ctx(&policy, &fingerprint);
    evaluate(&mut workflow, &context);
    workflow
        .transition(&WorkflowEvent::Denied, &context)
        .unwrap();
    assert!(!should_remind(
        AuditDecision::Deny,
        AuditResult::NotAttempted,
        workflow.state()
    ));
}

#[test]
fn withheld_approval_never_schedules_a_reminder() {
    let (mut workflow, policy, fingerprint, _requester, circle) = prepared();
    let context = ctx(&policy, &fingerprint);
    evaluate(&mut workflow, &context);
    workflow
        .transition(&WorkflowEvent::ApprovalRequired, &context)
        .unwrap();
    assert!(!should_remind(
        AuditDecision::Deny,
        AuditResult::NotAttempted,
        workflow.state()
    ));
    assert_eq!(workflow.state(), WorkflowState::ApprovalRequired);
    let _ = circle;
}

#[test]
fn failed_execution_never_schedules_a_reminder() {
    assert!(!should_remind(
        AuditDecision::Allow,
        AuditResult::Failed,
        WorkflowState::Failed
    ));
    assert!(!should_remind(
        AuditDecision::Allow,
        AuditResult::Succeeded,
        WorkflowState::ExecutionStarted
    ));
}

#[test]
fn reminder_with_a_non_future_due_time_is_refused() {
    let (_workflow, _policy, _fingerprint, requester, circle) = prepared();
    let action = regia_domain::ObjectId::new();
    assert!(
        Reminder::new(ReminderRecord {
            action,
            circle,
            owner: requester,
            created_at: at(10),
            due_at: at(10),
        })
        .is_err()
    );
}
