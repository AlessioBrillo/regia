# ADR-002 — Data model and source of truth

- Status: accepted (trial, 2026-12-27)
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

**Trial (owner decision, 2026-12-27): alternative A on each phone**, one SQLite database (`rusqlite`, bundled) as the single
source of truth ([`core/app/src/store.rs`](../../core/app/src/store.rs)). An object is kept as its `Envelope` JSON, the
logical contract; the columns beside it only serve the queries. A change, its audit record and what the family must
receive are one transaction. Shared changes stay operations ordered by the relay (ADR-003).

Why not the others: DAT-01 rejected none, and nothing the product shares needs the merge of a CRDT (B) or a declared
authority for each datum (D). The database is not encrypted beyond what Android does for every app: a key of its own, lost
or damaged, would make the notes unreadable.

## Trial note (MVP-3, 2026-12-14)

Under the [ADR-003](003-sync-engine-conflict-semantics.md) trial the source of truth for every object, shared ones
included, stays the store on each device; the relay holds ciphertext operations, never the truth.

## Evidence

None for the decision itself. Schema v0 (`regia-domain`, `Envelope`) is a logical wire contract that is
independent of storage: it carries no revision, clock or merge metadata, so it does not pre-empt this ADR or ADR-003.
Benchmark plan and synthetic dataset: [DAT-01](../experiments/DAT-01-data-model-sync.md); increments 1-4 are executed, see `docs/experiments/dat-01/`.

Increment 3 ([results](../experiments/dat-01/results-increment-3.md)): migration (S-06), long backlog (S-08) and alternative C (hybrid) measured. No gate listed in the card rejects an alternative; the frozen S-08 byte criterion is missed by all three, so it cannot choose, and its meaning is an owner decision. The Decision stays pending.

**Label mapping (2026-11-29).** DAT-01 names its alternatives differently from this ADR: a reader who compares the letters without translating them would conclude the opposite of what was measured. Mapping, with no alternative added, removed or redefined: DAT-01 `A` (Automerge document plus SQLite projection) is this ADR's **B**; DAT-01 `B` (SQLite as truth, explicit versioned op log and custom sync) is this ADR's **A** and **C** — DAT-01 did not separate a plain versioned relational schema from one with a dedicated sync engine, so it cannot choose between the two; DAT-01 `C` (hybrid) is this ADR's **D**. This note only prevents a misreading of evidence; the Decision stays pending.

Increment 4 ([results](../experiments/dat-01/results-increment-4.md)): alternative B's wire encoding changed from untagged JSON to tagged compact framing; all three alternatives were re-run under the rules frozen before the run. B's S-08 byte ratio fell from 31.6x to 15.3x, while all three still miss the unchanged 10x criterion; no card gate rejects an alternative. The label mapping above applies to these results. No decision is taken here. The owner recorded the interpretation of the byte criterion on 2026-11-30 ([note](../experiments/dat-01/decision-s08-byte-criterion.md)): a reported metric, not a gate on its own; CL-01 remains a precondition.

Schema v0 amendment (2026-11-27): the owner decision that an *area* is where an object is filed and a *circle* is who can see it is now a logical type (`Area { id, name, parent }`) and an optional `Fact<AreaId>` on `ObjectHeader`. A model-proposed area must carry a source; a person's confirmed choice may carry an unsourced reason. This changes the wire contract of the logical schema only (fixtures and contract suite updated); it chooses no storage, revision or merge representation, so ADR-002 stays `proposed`.

The file store of the first trial, measured on 2026-12-25 (release build in a Linux container on the desktop, one change at a time,
40 changes for each size, synthetic notes; no phone):

| Notes | Change p50 / p95 | Read all |
|---|---|---|
| 100 | 2.9 / 3.5 ms | 0.4 ms |
| 500 | 6.3 / 7.1 ms | 2.5 ms |
| 1000 | 10.4 / 11.4 ms | 4.9 ms |
| 2000 | 35.1 / 40.6 ms | 11.1 ms |

The whole file was rewritten at every change, so the cost grew with the notes, closed ones too.

The database, measured on 2026-12-27 with [`store_bench`](../../core/app/examples/store_bench.rs) (release build in a Linux
container on the same desktop, busy with other work; the last 100 changes at each size, one note in ten left open; no
phone):

| Notes | Capture p50 / p95 | Done p50 / p95 | Read the open notes |
|---|---|---|---|
| 100 | 3.8 / 7.7 ms | 3.8 / 6.8 ms | 0.3 ms |
| 1000 | 3.3 / 5.7 ms | 3.3 / 8.3 ms | 2.0 ms |
| 5000 | 3.2 / 9.2 ms | 3.2 / 7.3 ms | 26.6 ms (500 open) |

The cost of a change no longer grows with the history. The target, 50 ms at p95 with 5000 notes, is still to be measured on
a phone.

## Consequences

SQLite is compiled into the core for each ABI. A change reads and writes only what it touches. Full-text search is in the
same library (ADR-011).

## Migration / rollback

The first opening of 0.12 moves the files of the earlier versions in, compares and keeps them in `legacy/` for 30 days. An
unreadable line stops the move and leaves everything as it was. A backup made before still restores. The schema has a
version, and a store made by a newer app is refused.

## Residual risks

Who can read the app's private directory (a rooted phone) reads the notes (R-24). The measure on a phone is still missing.

## Conditions to reopen

A phone where a change takes more than 50 ms at p95 with 5000 notes, a shared text that several people edit at once, or a
database found damaged.
