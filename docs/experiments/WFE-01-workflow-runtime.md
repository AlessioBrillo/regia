# WFE-01 — Workflow runtime spike (state machine + outbox vs Temporal)

> Code archived on 2026-12-27: the files named here are at the tag `archive/spikes-2026-12`.

Status: **increment 1 withdrawn (2026-12-06), to be redone.** Report §4.7, §5.3. Feeds ADR-007. Owner: @AlessioBrillo ([#17](https://github.com/AlessioBrillo/regia/issues/17)).

Naming: the report calls this spike "WF-01", which collides with workflow WF-01 of §5.1 (capture → proposal). This
repository calls the spike **WFE-01** (workflow *engine*). ADR-007 uses the same name.

```text
ID / version / owner:            WFE-01 / v1 (increment 1 withdrawn) / @AlessioBrillo
Technical question:              Can a persistent state machine + outbox meet recovery, timer and human-wait
                                 requirements, or does durable execution (Temporal) remove enough risk to justify
                                 its operational and data-handling cost?
Linked vision requirement:       AR-07, AR-08; R-06; workflows WF-03, WF-05
Initial hypothesis/alternatives: A  Persistent state machine + transactional outbox + workers
                                 B  Temporal or an equivalent durable-execution runtime
                                 No alternative is preferred; Temporal is not introduced merely because an agent exists.
Relevant threat model:           T-08, T-09 (docs/threat-model)
Reproducible setup:              Runtime + version, OS, storage, simulated external service, fault injector
Method and test inputs:          The riskiest realistic workflow, below; cases W-01..W-06
Metrics collected and units:     See "Metrics"
Raw results and repetitions:     Increment 1 ran on A and was withdrawn; see [the note](wfe-01/results-increment-1-2026-12-06.md). B not executed
Failed cases / limits:           Increment 1 proved nothing: W-03/W-04 never retried or duplicated a delivery
Effect on requirements:          None yet (ADR-007 proposed)
Decision: adopt/trial/defer/reject:  None (no valid evidence yet)
Linked ADR:                      ADR-007
Conditions that would reopen:    Recovery or timer requirements grow beyond what was tested; sensitive payloads
                                 cannot be kept out of history; operating cost changes materially
```

## Workflow under test

`input → extraction → approval → simulated external side effect → timeout → retry → reconciliation`, following the
WF-03 state machine: `requested → … → policy_evaluated → approved → execution_started → succeeded | failed |
outcome_unknown → reconciled → completed | compensated`. The external system is a **simulator** that can accept then
time out, accept twice, fail permanently, or answer late. No real account is used.

A reference implementation of that state machine lives in
`core/domain/src/workflow.rs`. It covers W-02, W-05 and W-06 at domain level and
is a specification only: it does not persist state, run workers or inject faults. W-03/W-04 (retry and double click)
now have domain-level contract coverage in
`core/domain/tests/idempotency.rs`, under an in-memory compliant executor;
this spike must still verify the external side effect with its simulator.

## Cases

| ID | Case | Required result |
|---|---|---|
| W-01 | Process crash between each pair of steps | Resumes; no step lost |
| W-02 | Timeout after the simulator accepted the request | State `outcome_unknown`, reconciled before any retry |
| W-03 | Retry and replay with the same idempotency key | Exactly one side effect |
| W-04 | Double click / duplicate delivery | Exactly one execution |
| W-05 | Approval expires; payload or recipient changes after approval | Approval invalid; new approval required |
| W-06 | Permissions change or token revoked while waiting for approval | Re-evaluated; denied if no longer valid |
| W-07 | Human wait of hours/days; timer survives restart | Resumes at the right time |
| W-08 | Workflow definition changes while instances are in flight | Declared versioning behaviour |
| W-09 | Cancellation, and compensation of a reversible action | Declared as cancellable / compensable / irreversible |
| W-10 | Sensitive payload handling | Not copied into history/logs beyond what is declared |

## Rules fixed for increment 1 (2026-12-06; withdrawn, to be amended before the redo)

These were committed together with the results, so they were not frozen before the run. The redo freezes an amended
copy in its own PR first.

1. Source of truth = `Workflow` serialised with `serde_json`; the spike does not change the domain state machine.
2. Outbox = one entry per `ExecutionStarted`, key = the proposal's `IdempotencyKey`.
3. Simulator outcomes: `accept`, `accept_then_timeout`, `accept_twice`, `fail`, `late`; a ledger keyed by key means at
   most one external effect per key.
4. W-01: crash after every pair of consecutive steps; replay from snapshot; no step lost or invented. Declared limit:
   not a real power loss.
5. `TimedOut` leads only to `OutcomeUnknown`; a retry requires `Reconciled`.
6. `Payload::Debug` is redacted; no payload or canary in report, RAW or logs.
7. Gate: 0 duplicate effects, 0 unauthorised executions, 100% of cases in a declared state, clean canary scan.
8. A `miss` is reported and explained; no threshold is changed.
9. Scope: W-01..W-06 only; W-07..W-10 stay open. Alternative A only; B not executed.

## Metrics

| Metric | Unit |
|---|---|
| Duplicate side effects across all fault injections | count (must be 0) |
| Faults ending in a consistent, observable state | % (target 100%, §8.3) |
| Unauthorised executions | count (must be 0) |
| Recovery time after crash | s |
| Code and operational surface: LOC, services to run, on-call procedures | counts |
| Diagnosis: time to explain an injected failure from traces alone | min |
| Sensitive data present in workflow history/logs | objects found (target 0) |

## Gate and scoring

1. **Gate first:** zero duplicate side effects, zero unauthorised executions, 100% of injected faults in a coherent
   observable state, and external-side-effect state verified, not just the internal database (§8.3). Idempotency of
   external effects is required under either option.
2. Survivors scored with the frozen weights in [`TEMPLATE.md`](TEMPLATE.md).
3. Criteria to adopt Temporal (§4.7): recovery and timers clearly simpler to demonstrate, adequate human-wait and
   versioning support, sensitive payloads kept out of history, acceptable operations.

## Out of scope

Real connectors (WF-07), AI model behaviour (WP4), reminders as a product feature (WF-05) beyond the timer test.
