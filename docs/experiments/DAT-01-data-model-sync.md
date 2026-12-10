# DAT-01 — Data model and sync benchmark

Status: **increments 1-4 executed; no alternative selected; CL-01 is a precondition for ADR-002/003.** Increment 1: S-01..S-05, S-07, S-11 on alternatives A and B (results in [`dat-01/`](dat-01/)). Increment 2: clocks, a real process kill for S-07 and S-12 landed in #31; S-09 and S-10 are in [`dat-01/results-increment-2.md`](dat-01/results-increment-2.md); S-06, S-08 and alternative C ran in increment 3 ([`dat-01/results-increment-3.md`](dat-01/results-increment-3.md)); S-07 and S-12 were not run on C. Increment 4 re-ran all three after alternative B's wire encoding changed ([`dat-01/results-increment-4.md`](dat-01/results-increment-4.md)). No alternative is selected. Report §4.3, §4.4, §7.3.
Feeds ADR-002 and ADR-003. Owner: @AlessioBrillo ([#17](https://github.com/AlessioBrillo/regia/issues/17)).

```text
ID / version / owner:            DAT-01 / v1 (increments 1-4 executed) / @AlessioBrillo
Technical question:              Which structure is the single source of truth for each object, and which
                                 data-model + sync combination preserves user intent, converges, isolates
                                 circles and recovers from crashes?
Linked vision requirement:       AR-02 (local-first), AR-03 (deterministic convergence), AR-04, AR-11, AR-13
Initial hypothesis/alternatives: A  Automerge (CRDT) as truth for collaborative objects + SQLite projection
                                 B  SQLite as truth with explicit operation log / versions + custom sync
                                 C  Hybrid: CRDT for a bounded set of objects, SQL for the rest
                                 No alternative is preferred. Others may be added before results are seen.
Relevant threat model:           T-02, T-03, T-04, T-13 (docs/threat-model)
Reproducible setup:              Dataset below; OS/device/versions recorded per run in the results table
Method and test inputs:          Scenarios S-01..S-12 over the dataset, 2 and 5 clients
Metrics collected and units:     See "Metrics"
Raw results and repetitions:     Minimum 10 repetitions per scenario, raw logs kept: dat-01/results-*.md, bench-raw-*.txt
Failed cases / limits:           All three alternatives miss the S-08 byte criterion (a metric, owner note 2026-11-30)
Effect on requirements:          AR-02, AR-03 still open: no alternative is rejected by a gate
Decision: adopt/trial/defer/reject:  None yet; ADR-002/003 proposed until CL-01
Linked ADR:                      ADR-002, ADR-003
Conditions that would reopen:    A scenario outside S-01..S-12 loses data silently; a new candidate
                                 library; a change of the schema's authority model
```

## Conflict rules fixed by the owner for this spike (2026-11-12)

Fixed so that every alternative is judged against the same behaviour. They are **spike constraints**, not ratified
semantics: they become decisions only through ADR-003 accepted with evidence.

- **S-03, same field edited concurrently:** the write with the greatest hybrid logical clock wins (ties broken by device
  id). Every other concurrent value stays visible as a conflict until someone writes the field again; writing the lost
  value back restores it. No silent loss.
- **S-05, delete vs an edit the delete had not seen:** the edit resurrects the object and the deleter gets a notice.
  An edit made after seeing the delete is refused, as the object is deleted until restored (S-04).

## Rules fixed for increment 2 (2026-11-14, before any result)

Same status as above: spike constraints, ratified only by ADR-002/003 accepted with evidence. Frozen before
increment 2 runs, so results cannot bend them.

- **S-09, member removed while a device is offline:** the cut is causal, not by clock. Every op by the revoked
  author that is not in the causal past of the revocation is refused by the circle, quarantined on the device and
  shown to an admin as a proposal. Never lost silently, never merged automatically (extends owner answer Q5). Offline
  work done before the revocation but not yet synced is quarantined too: stricter, and clock skew cannot bypass it.
- **S-10, object moved to another circle:** it disappears from the old circle's index, cache and view. Versions
  already downloaded by members who are not in the new circle stay in their local history only, are not searchable
  and receive no later change (consistent with T-02: downloaded copies cannot be recalled).
- **Alternative C split:** document and note text on Automerge; tasks, events, persons, sources, memberships and
  approvals on SQLite with an op log.
- **S-06, migration v0→v1:** a v0 client keeps and forwards fields it does not know without loss, shows what it
  understands and flags "update the app". It writes only v0 fields.
- **S-10, concurrent edit in the old circle (added 2026-11-15, before any S-10 result):** an edit made offline in the
  old circle by someone who had not seen the move does not reappear there. It is quarantined on the device of
  whoever moved the object, shown to them as a proposal, and its author gets a notice. Same mechanism as S-09: never
  lost silently, never merged automatically.
- **S-10, move with open conflicts (added 2026-11-15):** refused with "resolve the conflicts first". Nothing is
  carried across circles.
- **Clocks:** the HLC merges every received stamp and is persisted across restarts; a stamp more than 60 s ahead of
  the receiver's clock is refused as skew. Default chosen by the engineer, reviewable before results.

## Rules fixed for increment 3 (2026-11-20, before any result)

Same status: spike constraints, frozen before S-06, S-08 and alternative C run.

- **S-06, the v1 delta:** v1 is v0 plus one optional field, `area`. It lives in the spike only (not in `core/domain`)
  and has no product semantics; it stands in for the field AI-01 increment 2 will introduce. "Mid-sync" means v0 and v1
  replicas in the same circle, syncing in both directions.
- **S-06, pass:** no object lost or unreadable; a v0 replica keeps and forwards `area` unchanged, flags the object
  "update the app", and refuses to write `area`; once a v1 replica syncs again its `area` is intact. The canary scan
  is clean.
- **S-08, backlog:** 5 clients, each making 1000 offline operations on its circles, then all reconnect. Seeds `1..=10`.
- **S-08, pass:** in-process convergence p95 < 5 s (a lower bound: no network, as in `examples/bench.rs`), bytes
  transferred at most 10x the net payload of the operations, no silent loss, canary scan clean. A miss is reported as
  a miss, not as a reason to change the threshold.
- **Alternative C** is judged on the same scenarios and gates as A and B, with the split frozen above.

## Rules fixed for increment 4 (2026-11-29, before any result)

Same status as above: spike constraints, frozen before any increment 4 run. This increment changes **one implementation**, not the rules. Audit note: the wire implementation was committed before this freeze section was committed; no increment 4 run happened in between, so the rules were still fixed before any result was seen.

- **Alternative B wire:** a tagged compact encoding (`postcard` 1.1.3) replaces the untagged JSON of increment 3. The SQLite store, its JSON `vv` column, the conflict rules and the schema rules are unchanged. Unknown tags are refused, never decoded as JSON.
- **S-08 workload unchanged:** 5 clients, 1000 offline operations each, seeds `1..=10`. The payload denominator stays "ids, field names and values" (`spikes/dat01/src/backlog.rs`); protocol metadata is still excluded.
- **All three alternatives** A, B and C run under these same rules, on one recorded host. Timings remain in-process lower bounds; byte counts are deterministic.
- **The byte criterion stays frozen at 10x** under the increment 3 rules: a miss is still reported as a miss and no threshold is changed. Its interpretation is tracked separately in [the S-08 criterion note](dat-01/decision-s08-byte-criterion.md); the owner recorded it on 2026-11-30 (a reported metric, not a gate on its own).
- No ADR is accepted by this increment; ADR-002/003 stay `proposed`.

Harness: [`spikes/dat01`](../../spikes/dat01). Increment 1 runs both alternatives through one trait and one
deterministic simulator, over the synthetic dataset, with a differential property test (same history on A and B must
give the same visible state) and the canary scan after every workload.

## Questions the spike must answer (report §4.3)

1. What is the single source of truth for each object: a CRDT document, a SQL table or a domain event?
2. How is the local index kept consistent with the source, and rebuilt after corruption or migration?
3. How is it prevented that an index, notification, cache or search result reveals unauthorised metadata?
4. How do merge and delete behave when a member has been removed or no longer holds the keys?

## Dataset (synthetic, reproducible)

Generated by `core/domain/examples/dat01.rs`, a pure function of `(seed, profile)`. Every line is a schema-v0
`Envelope`, built through the same validation as the contract suite in `core/domain/tests`. No personal data.

```text
cargo run -p regia-domain --example dat01 -- <seed> <small|large> > dataset.jsonl
```

| Profile | Circles | Principals | Persons | Sources | Tasks+events+documents | Lines (seed 42 / 1) |
|---|---:|---:|---:|---:|---:|---:|
| small | 6 | 4 | 7 | 12 | 36 | 76 / — |
| large | 40 | 50 | 90 | 400 | 6000 | — / 6652 |

Properties (asserted by the example's tests, which run in the CI gate):

- Same seed gives identical bytes; different seeds differ.
- Circles nest to depth ≥ 3; every label, server visibility, source kind and date role appears.
- Every reference resolves **and stays inside its circle** (parent circle, membership, source refs, assignees,
  participants).
- `restricted` and `secret` objects are never `server_readable`.
- **Canaries:** exactly the `restricted`/`secret` titles contain `CANARY-<circle>-<n>`. A canary found in an index,
  log, cache, notification, snippet, prompt or export visible to a principal who may not read that object is a
  **security failure** (AR-04), regardless of any performance result.

Seeds: `1..=10` for the repetitions; `42` is the reference seed for documentation.

## Scenarios

Each scenario runs for every alternative, with 2 and with 5 clients unless stated, with offline periods injected.

| ID | Scenario | Intent that must survive |
|---|---|---|
| S-01 | Offline writes on every client, then reconnect | All writes present or explicit conflict |
| S-02 | Same object edited concurrently on two clients (different fields) | Both edits |
| S-03 | Same field edited concurrently | Explicit, deterministic outcome; no silent loss |
| S-04 | Delete, then restore | Restored state equals pre-delete state |
| S-05 | Delete on one client vs edit on another | Declared rule; user informed |
| S-06 | Schema migration v0→v1 while clients are mid-sync | No object lost or unreadable |
| S-07 | Crash during a write (process kill, power-loss simulation) | Store consistent on restart, no torn object |
| S-08 | Return online after a long offline backlog | Convergence time and bytes bounded |
| S-09 | Member removed while a device is offline; device returns with edits | Edits rejected/quarantined per the ADR; no access to later data |
| S-10 | Object moved to another circle | No residue in the old circle's index/cache |
| S-11 | Rebuild all indexes from the source of truth | Identical results before and after |
| S-12 | Simultaneous access from several local processes | No corruption, no lost update |

## Metrics

| Metric | Unit | Notes |
|---|---|---|
| Intent preserved | % of operations whose effect is visible or explicitly conflicted | Per scenario |
| Automatic vs manual conflicts | count | |
| Convergence time | ms, p50/p95 | From last reconnect to identical state on all clients. Owner target (#15 q10): p95 < 5 s with 5 clients |
| Bytes transferred | bytes | Per scenario |
| Query latency, typical queries | ms, p50/p95 | Queries defined before running; local, device baseline. Owner target (#15 q10): local write p95 < 50 ms; 0 silent losses |
| Index rebuild time | s | Per profile |
| Storage and history growth | bytes; bytes per operation | After N operations |
| Post-crash outcome | consistent / inconsistent | S-07 |
| Deletion correctness | objects wrongly retained | S-04, S-05, S-10 |
| Isolation | canaries found outside authorised view | Must be 0 |
| Complexity | adapter LOC; hours to diagnose an injected fault | Reported, lowest weight |

## Gate and scoring

1. **Gate first (pass/fail, not averaged):** zero isolation failures (no canary leak); 100% of tested scenarios
   converge or surface an explicit conflict with no silent loss (report §8.3); crash scenarios end consistent; export
   round-trips. An alternative that fails any gate is rejected regardless of score.
2. Only survivors are scored with the **frozen weights** in [`TEMPLATE.md`](TEMPLATE.md). Weights change only before
   results are seen.
3. A synthetic performance benchmark alone never selects an alternative (report §4.3 gate).

## Out of scope

Encryption of the stored/synced data (CRY-01), policy evaluation (POL-01), client framework (CL-01). DAT-01 must be
runnable with plaintext fixtures first; the E2EE interaction is a follow-up recorded in ADR-002/003 before acceptance.
The generator is the dataset, not the harness: the client/merge simulator is built in the WP2 spike once the candidates
are fixed.
