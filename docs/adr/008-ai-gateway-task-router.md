# ADR-008 — AI gateway and task router interface

- Status: accepted (trial, 2026-12-25)
- Date: 2026-11-07
- Owner: Principal Engineer (area owners per [GOVERNANCE](../../GOVERNANCE.md))
- Requirements: AR-09, AR-10, R-07

## Context

A common `TaskRequest` / `TaskResult` contract with data classification, allowed scope, capabilities, latency budget, offline requirement and recorded model/provider/version (report §4.8). A fallback must never silently change data treatment.

## Alternatives considered

A. Thin adapter per runtime behind a versioned schema.
B. Generic universal adapter up front.

## Evaluation method

Implement at least two real runtimes before generalizing; contract tests per adapter; routing decisions audited without prompt content.

## Decision

**Trial** (owner decision 2026-12-25): alternative A, one thin adapter for each runtime behind the task contract. The
router decides on metadata before a prompt exists, deterministic code checks every answer, and a failure is an error: it
never becomes a success or a silent change of runtime. Which runtime is used, if any, is ADR-009.

## Evidence

Partial: the AI-01 task contract, router and R0 baseline ([results 2026-11-27](../experiments/ai-01/results-increment-1-r0-2026-11-27.md),
117/124, 0 dangerous). A second real runtime went through the gateway on 2026-12-25
([results](../experiments/ai-01/results-gateway-r3-2026-12-25.md)): a local model, whose unusable answers were refused
and whose failure half way became an error each time. The cloud runtime has not answered yet: the account has no billing.

## Consequences

The contract stays in the spike; the app calls the rules directly. It moves to `core/` only when ADR-009 chooses a model.

## Migration / rollback

Nothing in the app depends on it: without a model the rules go on as they are.

## Residual risks

The validator refuses malformed answers, not wrong ones: 8 of the 20 real answers were wrong and passed, 4 of them
dangerously. A person confirms every date. Consent and `canary` routing to a cloud runtime are tested with fakes only.

## Conditions to reopen

A cloud runtime that does not fit the contract, or a task that is not one short text in and one proposal out. Everyday
family logistics stay out of any cloud route until a targeted review (roadmap, 2026-12-24).
