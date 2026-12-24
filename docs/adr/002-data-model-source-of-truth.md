# ADR-002 — Data model and source of truth

- Status: proposed (in trial since 2026-12-10, not ratified)
- Date: 2026-11-07
- Owner: Principal Engineer (area owners per [GOVERNANCE](../../GOVERNANCE.md))
- Requirements: AR-01, AR-03, AR-11, R-01, R-14

## Context

For each object type: is the single source of truth a CRDT document, a SQL table or a domain event log? How are local indexes kept consistent and rebuilt (report §4.3)?

## Alternatives considered

A. Versioned SQLite relational schema.
B. Automerge documents for collaborative objects.
C. Relational storage with a dedicated sync engine.
D. Hybrid with a declared authority per datum.

## Evaluation method

Benchmark DAT-01: 2 and 5 clients, offline edits, concurrent edits, delete/restore, schema migration, crash during write, circle isolation. Security and consistency gates pass first; only then compare latency and cost.

## Decision

**Pending.** Not ratified before the evaluation above produces reproducible evidence (report §14.2).

**In trial, MVP-1 to MVP-9:** the truth is on each phone: a file of objects rewritten atomically and an append-only audit,
with shared changes as operations (ADR-003). DAT-01 rejected none of its alternatives, and this file store is not one
of the measured ones: it is enough for one person's notes and a family's list.

Constraint: Automerge + SQLite is a candidate, not a decision.

## Trial note (MVP-3, 2026-12-14)

Under the [ADR-003](003-sync-engine-conflict-semantics.md) trial the source of truth for every object, shared ones
included, stays the store on each device (today JSON lines); the relay holds ciphertext operations, never the truth.
This ADR stays `proposed`: the trial chooses no storage engine.

## Evidence

None for the decision itself. Schema v0 (`regia-domain`, `Envelope`) is a logical wire contract that is
independent of storage: it carries no revision, clock or merge metadata, so it does not pre-empt this ADR or ADR-003.
Benchmark plan and synthetic dataset: [DAT-01](../experiments/DAT-01-data-model-sync.md); increments 1-4 are executed, see `docs/experiments/dat-01/`.

Increment 3 ([results](../experiments/dat-01/results-increment-3.md)): migration (S-06), long backlog (S-08) and alternative C (hybrid) measured. No gate listed in the card rejects an alternative; the frozen S-08 byte criterion is missed by all three, so it cannot choose, and its meaning is an owner decision. The Decision stays pending.

**Label mapping (2026-11-29).** DAT-01 names its alternatives differently from this ADR: a reader who compares the letters without translating them would conclude the opposite of what was measured. Mapping, with no alternative added, removed or redefined: DAT-01 `A` (Automerge document plus SQLite projection) is this ADR's **B**; DAT-01 `B` (SQLite as truth, explicit versioned op log and custom sync) is this ADR's **A** and **C** — DAT-01 did not separate a plain versioned relational schema from one with a dedicated sync engine, so it cannot choose between the two; DAT-01 `C` (hybrid) is this ADR's **D**. This note only prevents a misreading of evidence; the Decision stays pending.

Increment 4 ([results](../experiments/dat-01/results-increment-4.md)): alternative B's wire encoding changed from untagged JSON to tagged compact framing; all three alternatives were re-run under the rules frozen before the run. B's S-08 byte ratio fell from 31.6x to 15.3x, while all three still miss the unchanged 10x criterion; no card gate rejects an alternative. The label mapping above applies to these results. No decision is taken here. The owner recorded the interpretation of the byte criterion on 2026-11-30 ([note](../experiments/dat-01/decision-s08-byte-criterion.md)): a reported metric, not a gate on its own; CL-01 remains a precondition.

Schema v0 amendment (2026-11-27): the owner decision that an *area* is where an object is filed and a *circle* is who can see it is now a logical type (`Area { id, name, parent }`) and an optional `Fact<AreaId>` on `ObjectHeader`. A model-proposed area must carry a source; a person's confirmed choice may carry an unsourced reason. This changes the wire contract of the logical schema only (fixtures and contract suite updated); it chooses no storage, revision or merge representation, so ADR-002 stays `proposed`.

The file store in trial, measured on 2026-12-25 (release build in a Linux container on the desktop, one change at a time,
40 changes for each size, synthetic notes; no phone):

| Notes | Change p50 / p95 | Read all |
|---|---|---|
| 100 | 2.9 / 3.5 ms | 0.4 ms |
| 500 | 6.3 / 7.1 ms | 2.5 ms |
| 1000 | 10.4 / 11.4 ms | 4.9 ms |
| 2000 | 35.1 / 40.6 ms | 11.1 ms |

The whole file is rewritten at every change, so the cost grows with the notes, closed ones too. It is enough for a trial of
weeks. A phone is slower than this desktop, so the 50 ms target may be missed well before 2000 notes: measure on a phone in
HT-10 or HT-11, and replace the store before a product that people keep for years.

## Consequences

To be filled when the decision is taken.

## Migration / rollback

To be filled when the decision is taken.

## Residual risks

To be filled when the decision is taken.

## Conditions to reopen

Not decided yet. The file store is replaced when a
phone is measurably slow on a change (the target is a local write p95 under 50 ms) or when search needs an index
(ADR-011).
