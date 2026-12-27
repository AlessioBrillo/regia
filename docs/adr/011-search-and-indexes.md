# ADR-011 — Search and index strategy

- Status: accepted (trial, 2026-12-27)
- Date: 2026-11-07
- Owner: Principal Engineer (area owners per [GOVERNANCE](../../GOVERNANCE.md))
- Requirements: AR-04, AR-11, R-09

## Context

Order: deterministic queries and access filters, then local full-text (SQLite FTS5), then semantic indexing, then hybrid search only after a recall benchmark (report §4.9). Vectors are derived data: rebuildable and deletable together with their sources.

## Alternatives considered

A. SQL + FTS5 only.
B. SQL/FTS plus a local vector index.
C. Dedicated search engine.

## Evaluation method

Benchmark SQL/FTS first. Retrieval tests must include queries the user is not entitled to answer: the correct result is no disclosure.

## Decision

**Trial (owner decision, 2026-12-27): alternative A**, queries and FTS5 in the store of ADR-002, on the phone. Rules read a
question ("cosa ho giovedì?") as which notes, whose and when ([`ask.rs`](../../core/assist/src/ask.rs)); the store finds
them. The answer is a list of notes and how the question was read, never a sentence made up. No model and no vectors.

Constraint: filter by circle and confidentiality before results, snippets or model context.

## Evidence

[ASK-01](../experiments/ask-01/rules-ask-v1.md): 39 of 40 frozen questions at the first run, 40 after one fix, no wrong
attribution left. One author wrote questions and rules.

## Consequences

The index holds the words of each note a second time, in the same database and backup rules. It is rebuilt from the notes
and forgets a word as soon as the note loses it (`secure-delete`).

## Migration / rollback

The index is version 2 of the store's schema, filled from the notes at the first opening. Dropping it loses nothing.

## Residual risks

A question in other words may be read wrong: the reading is written above the answer, and when nothing matches the app shows
the notes with the same words and says so.

## Conditions to reopen

A person who cannot find a note they wrote, by asking or by its words; or answers that need more than a list of notes.
