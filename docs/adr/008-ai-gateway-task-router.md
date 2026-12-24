# ADR-008 — AI gateway and task router interface

- Status: proposed (waiting for the AI-01 runs)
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

**Pending.** Not ratified before the evaluation above produces reproducible evidence (report §14.2).

Constraint: no over-abstract adapter before two real runtimes exist.

## Evidence

Partial: the AI-01 task contract, router and R0 baseline ([results 2026-11-27](../experiments/ai-01/results-increment-1-r0-2026-11-27.md),
117/124, 0 dangerous). A local model has answered in one incomplete run (2026-12-24) that did not go through the
gateway, so the gateway has still been exercised with one runtime only.

## Consequences

To be filled when the decision is taken.

## Migration / rollback

To be filled when the decision is taken.

## Residual risks

To be filled when the decision is taken.

## Conditions to reopen

Not decided yet. It is settled when two real runtimes pass the contract suite. Everyday family logistics stay out
of any cloud route until a targeted review (roadmap, 2026-12-24).
