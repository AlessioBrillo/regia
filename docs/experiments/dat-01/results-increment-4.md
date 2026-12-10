# DAT-01 results, increment 4 — 2026-11-29

Alternative B's wire encoding changed from untagged JSON to a tagged compact format, on the rules frozen in the [experiment card](../DAT-01-data-model-sync.md#rules-fixed-for-increment-4-2026-11-29-before-any-result) before any run. Thresholds, scenario and payload definition are unchanged. Code: [`spikes/dat01`](../../../spikes/dat01). Raw output: [`bench-raw-increment-4.txt`](bench-raw-increment-4.txt). Earlier increments: [1](results-2026-11-13.md), [2](results-increment-2.md), [3](results-increment-3.md).

```text
cargo test -p regia-spike-dat01 --locked
cargo run -p regia-spike-dat01 --example bench --release --locked -- 10
cargo run -p regia-spike-dat01 --example backlog --release --locked -- 10 1000
```

## Setup (recorded, not assumed)

| Item | Value |
|---|---|
| Wire change | `postcard` 1.1.3 with default features off; one tag byte (`1`). Unknown tags are refused. SQLite store and its JSON `vv` column unchanged. |
| Toolchain | `rustc 1.98.1 (48a229cea 2026-09-01)`, `cargo 1.98.1`, `rust:1.98.1` container, `--release` for the runs |
| Host | Intel Core 7 150U, Windows 11, container under WSL2 (Linux 6.18.33.2-microsoft-standard-WSL2), quieter than increment 3 |
| Alternatives | A `automerge` 0.12.0; B `rusqlite` 0.42.0 (bundled SQLite) with the new wire; C = A for `document`/`note`, B for everything else |
| Workload | Synthetic only. Every create carries `kind`; S-08 payload is ids, field names and values only. |
| Checks before the run | 95 tests pass, including the differential A = B = C, the canary scans, migration, revocation while offline and real process kill; [test log](tests-increment-4.txt) |

## Gate (pass/fail, not averaged)

| Check | A | B | C |
|---|---|---|---|
| S-08 convergence, no silent loss, canary scan (10 seeds x 5 clients x 1000 ops) | pass | pass | pass |
| S-08 threshold: in-process convergence p95 < 5 s | pass (2.0 s) | pass (1.2 s) | pass (1.1 s) |
| S-08 threshold: bytes <= 10x the net payload | **miss** (15.22x) | **miss** (15.32x) | **miss** (15.36x) |
| Scenarios S-01..S-05, S-09, S-10, S-11 and the differential test A = B = C | pass | pass | pass |
| S-06 migration, v0/v1 mixed sync | pass | pass | pass |
| S-07, S-12 (real process kill, several processes) | pass | pass | pass on A/B storage; C inherits A+B |

The frozen rule from increment 3 is applied literally: `examples/backlog.rs` still asserts the thresholds and still panics on a miss. **No threshold was changed and no miss was re-labelled.** The interpretation of the byte criterion is a separate owner decision, recorded on 2026-11-30 (after this paragraph was written) in [`decision-s08-byte-criterion.md`](decision-s08-byte-criterion.md).

S-08 detail (10 seeds; the p95 of ten values is the largest, the median is the mean of the two middle values, as in increment 3):

| | convergence ms, min / median / max | bytes on the wire (seed range) | payload | bytes / payload |
|---|---|---|---|---|
| A | 1 147 / 1 639 / 2 019 | 1 385 652 – 1 388 775 | about 91 300 B | 15.22x |
| B | 782 / 823 / 1 219 | 1 397 340 – 1 397 668 | about 91 300 B | 15.32x |
| C | 773 / 919 / 1 142 | 1 332 040 – 1 401 228 | about 91 300 B | 15.36x |

## Comparison with increment 3

| Measure | Increment 3 A / B / C | Increment 4 A / B / C | Reading |
|---|---|---|---|
| S-08 bytes / payload | 15.22 / 31.59 / 24.32 | 15.22 / 15.32 / 15.36 | B roughly halved; the three now cluster within 1% |
| S-08 convergence p95 (s) | 11.23 / 4.02 / 4.00 | 2.02 / 1.22 / 1.14 | A's increment-3 tail was not reproduced on this quieter host |
| Bench bytes, small 5 clients (median) | 49 513 / 46 364 / 63 655 | 49 513 / 26 251 / 49 994 | The wire change affects B and B-backed C, not A |
| Bench bytes, large 5 clients (median) | 32 139 / 122 270 / 95 193 | 32 139 / 71 596 / 61 337 | Same effect at scale |

Full bench medians/p95, storage per op and rebuild times are in the RAW file; intent stayed at 100 % and every forced conflict surfaced in every cell.

## Findings that matter for the ADRs

1. **Encoding removed the JSON penalty, not the workload overhead.** B's S-08 ratio fell from 31.6x to 15.3x and its bench bytes fell by roughly 40 %, which confirms increment 3 finding 1 (the old ratio measured the format). But all three alternatives now sit at about 15.3x, so the remaining overhead is common to the scenario: full-mesh sessions started fresh on every pass retransmit the whole log, and every op carries a full version vector. After this change the criterion still does not separate A, B and C.
2. **A's convergence tail was not reproduced here.** The 11.2 s seed of increment 3 became 2.0 s on a quieter host. This does not establish that A has no replay cost: the S-08 workload contains no revocations, and increment 3 explicitly asked for a re-measurement before relying on that tail. No convergence-cost claim should be quoted from the shared-host run.
3. **B is no longer the byte outlier, but its protocol shape is still heavier than A's on the wire.** B sends 1 397 kB against A's 1 386 kB at the same payload; the difference is small enough to be within encoding detail, not a design verdict. A still holds dependent edits aside on replay and has two revocation behaviours when combined with SQL; B keeps revocation per op. Those remain the design differences for ADR-003.
4. **A follow-up experiment, not a silent tuning, is needed to go below 10x.** The candidate is delta sync with peer state that survives a session, so the full log is not resent on each full-mesh pass. That is a protocol change with its own frozen rules; it is not part of this increment.
5. **Migration is still cheap; the encoding is fail-closed.** Unknown tags are refused rather than decoded as JSON, which keeps the byte measurement unambiguous. JSON is retained only as the equivalence oracle in `wire.rs` tests.

## Failed cases, limits, anomalies

- The S-08 example ends with the expected panic on the frozen thresholds: a miss is a miss.
- Timings are in-process CPU with no network; they are lower bounds, not end-to-end latency claims.
- The workload is the same synthetic 1000-op mix as increment 3 (about 10 % creates, 10 % forced conflicts, the rest status edits of own objects).
- S-07 and S-12 on C still cover the A and B storage underneath; a crash between C's two commits remains untested.
- Not covered: encryption (CRY-01), policy (POL-01), platform portability (CL-01), AI runtimes (AI-01), and workflow recovery (WFE-01).

## Scoring (frozen weights, [`TEMPLATE.md`](../TEMPLATE.md))

All three pass the isolation, intent and crash gates. Only measurable criteria are compared.

| Criterion (weight) | A | B | C | Basis |
|---|---|---|---|---|
| Security, privacy, isolation (20 %) | equal | equal | equal | 0 leaks, positive control in place |
| Functional correctness / intent (15 %) | equal | equal | equal | all scenarios and the differential test pass |
| Offline, convergence, recovery (15 %) | better on bytes, equal otherwise | equal | equal | converged p95 all < 5 s; byte ratios within 1 % |
| End-to-end latency (10 %) | about equal | about equal | about equal | sub-millisecond local writes; CPU-only sync time |
| Operability / diagnosis (10 %) | not measured | not measured | not measured | |
| Simplicity of evolution (5 %) | more library surface | all logic visible | two stores to reason about | judgement |
| Resources (5 %) | about equal | about equal | about equal | 15.22x / 15.32x / 15.36x; storage still favours A |
| Portability, multi-platform (10 %), AI (10 %) | not measured | not measured | not measured | CL-01, AI-01 |

No numeric total: a third of the weight is still unmeasured. A synthetic benchmark alone never selects an alternative (report §4.3).

## Outcome

**No ADR is accepted by this increment.** The encoding change removed the measurement artefact identified in increment 3; it did not change the decision situation. No alternative is rejected by a card gate. The frozen byte criterion is still missed by all three and is non-discriminating, so the owner **recorded the engineer's recommendation** in [`decision-s08-byte-criterion.md`](decision-s08-byte-criterion.md) on 2026-11-30: report the ratio as a metric with a known limit, keep isolation/intent/crash consistency as gates. The misses are not re-labelled. ADR-002 and ADR-003 stay `proposed`; their Evidence sections now point here. CL-01 remains a precondition for closing ADR-001/002/003.
