# ADR-003 — Sync engine and conflict semantics

- Status: accepted (trial, MVP-3, 2026-12-14)
- Date: 2026-11-07
- Owner: Principal Engineer (area owners per [GOVERNANCE](../../GOVERNANCE.md))
- Requirements: AR-02, AR-03, R-01, R-02

## Context

Sync is an application protocol (identity, causality, tombstones, schema versioning, replay, backpressure, policy at fetch and at materialization). A CRDT converges replicas but does not authorize edits or encode domain rules (report §4.4).

## Alternatives considered

A. Automerge sync.
B. Relational sync with server-ordered operations.
C. Hybrid per object type.

## Evaluation method

Benchmark DAT-01 and workflow WF-04 scenarios (offline reorder, revocation while offline). Merge rules per data type: checklist set, collaborative text, calendar interval, approval transition.

## Decision

**Trial, for the shared shopping list, assigned reminders** (owner decision 2026-12-14) **and appointments** (2026-12-27): alternative B. A shared
change is an operation carrying the whole object and the last version the author had seen; the relay gives the order.
A change made on top of an older version still applies, in relay order, and the app says whose change it replaced.
Operations of a removed device are refused and stay on it. CRDT (A) and hybrid (C) are not rejected.

## Evidence

Partial, increment 1 of [DAT-01](../experiments/DAT-01-data-model-sync.md): [results 2026-11-13](../experiments/dat-01/results-2026-11-13.md). Both alternatives met the spike rules (S-03 lww with visible conflict, S-05 resurrect with notice) and the isolation gate; no recommendation yet. The conflict rules were fixed by the owner for the spike only (2026-11-12) and are not ratified here. Revocation while offline (S-09), migration, backlog and alternative C ran in increments 2 and 3 (below).

Increment 3 (S-09/S-10 are in [increment 2](../experiments/dat-01/results-increment-2.md)) ([results](../experiments/dat-01/results-increment-3.md)): migration (S-06), long backlog (S-08) and alternative C (hybrid) measured. No gate listed in the card rejects an alternative; the frozen S-08 byte criterion is missed by all three, so it cannot choose, and its meaning is an owner decision. The Decision stays pending.

Increment 4 ([results](../experiments/dat-01/results-increment-4.md)): alternative B's wire encoding changed from untagged JSON to tagged compact framing; all three alternatives were re-run under the rules frozen before the run. B's S-08 byte ratio fell from 31.6x to 15.3x and convergence p95 was under 5 s for all three on a quieter host; all three still miss the unchanged 10x criterion. No card gate rejects an alternative, no conflict rule changed, and the Decision stays pending. The owner recorded the interpretation of the byte criterion on 2026-11-30 ([note](../experiments/dat-01/decision-s08-byte-criterion.md)): a reported metric, not a gate on its own; CL-01 remains a precondition.

## Consequences

Whole-object replacement: two edits to different fields of one item do not merge. Acceptable for a list item.

Since 2026-12-27 an operation keeps its id from the first attempt until it is seen on the relay, so a lost answer cannot
send an old state over a newer one. It also carries the protocol version: a phone that meets a newer one keeps what came
before, stops there and asks for an update, instead of skipping the change.

## Migration / rollback

The device store stays the truth; turning sharing off leaves a complete local copy.

## Residual risks

Evidence is DAT-01's conflict cases with SQLite and a spike protocol, not this implementation; its own tests are the
second half of the trial.

## Conditions to reopen

Shared text editing, shared objects other than list items and reminders, or a conflict a person finds wrong in HT-13.
