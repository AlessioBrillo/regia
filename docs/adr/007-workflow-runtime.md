# ADR-007 — State machine and outbox versus Temporal

- Status: deferred (2026-12-24)
- Date: 2026-11-07
- Owner: Principal Engineer (area owners per [GOVERNANCE](../../GOVERNANCE.md))
- Requirements: AR-07, AR-08, R-06

## Context

Workflows span milliseconds to days: approvals, timers, retries, external side effects, ambiguous outcomes (`outcome_unknown`) (report §4.7, §5.3).

## Alternatives considered

A. Persistent state machine + transactional outbox + workers.
B. Temporal or an equivalent durable-execution runtime.

## Evaluation method

Spike WFE-01 (report §4.7, where it is called WF-01; not to be confused with workflow WF-01 of §5.1): input → extraction → approval → simulated external side effect → timeout → retry → reconciliation, on both. Compare recovery, timers, human waits, versioning, payload handling and operational cost.

## Decision

**Pending.** Not ratified before the evaluation above produces reproducible evidence (report §14.2).

**Deferred:** reminders and family sync are scheduled by the phone and need no durable workflow on a server. WFE-01
gave no valid evidence.

Constraint: idempotency of external effects is required with either choice.

## Evidence

None valid yet. The `WF-03` state machine fixed by report §5.3 was implemented as a reference specification in
`core/domain/src/workflow.rs`, archived on 2026-12-27 at the tag `archive/spikes-2026-12`, with domain-level tests for cases W-02, W-05 and W-06.
WFE-01 increment 1 ran on 2026-12-06 and was **withdrawn** the same day: W-03/W-04 never retried or duplicated a
delivery, and its frozen rules were not followed (see the
[withdrawal note](../experiments/wfe-01/results-increment-1-2026-12-06.md)). It is not evidence for either
alternative. This records no choice between alternatives A and B; experiment plan:
[WFE-01](../experiments/WFE-01-workflow-runtime.md).

## Consequences

To be filled when the decision is taken.

## Migration / rollback

To be filled when the decision is taken.

## Residual risks

To be filled when the decision is taken.

## Conditions to reopen

Not decided yet. It wakes with the first effect outside Regìa that a retry could repeat: a message sent, a
booking, a calendar written.
