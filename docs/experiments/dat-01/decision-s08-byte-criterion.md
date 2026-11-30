# S-08 byte criterion — interpretation note (2026-11-29)

| Field | Value |
|---|---|
| Status | Owner decision recorded — 2026-11-30 |
| Experiment | [DAT-01](../DAT-01-data-model-sync.md) |
| Affects | ADR-002 and ADR-003 (both stay `proposed`) |

## Question

Increment 3 froze "bytes transferred at most 10x the net payload" inside the S-08 pass conditions. All three alternatives missed it (A 15.2x, B 31.6x, C 24.3x), so it cannot discriminate between them. The results file recorded the miss without changing the threshold and stated that the meaning of the criterion is the owner's call.

## Facts

- The denominator is user-intent bytes only (`spikes/dat01/src/backlog.rs`): object ids, field names and values. HLC stamps, device ids and version vectors are deliberately excluded.
- The numerator is every byte of every sync message (`spikes/dat01/src/sim.rs`), including retransmission of the whole op log on each full-mesh pass. The ratio therefore measures protocol overhead, not a user-visible outcome.
- The owner's decisive targets (threat model Q10) are local write p95 < 50 ms, convergence p95 < 5 s with 5 clients and 0 silent losses. No byte target was declared.
- Report §4.3 says a synthetic performance benchmark alone never selects an alternative; `TEMPLATE.md` puts Resources at 5%.

## Engineer recommendation (not a decision)

Keep as gates: zero canary leak (T-04), every intention preserved or explicitly conflicted (AR-03), crash scenarios ending consistent (T-13). Treat the byte ratio as a **reported metric with a known limit** and keep 10x as a reference threshold for reporting. Do not use it on its own to reject an alternative.

## Decision (2026-11-30)

The owner accepts the engineer recommendation. The byte ratio is a **reported metric with a known
limit**: 10x stays as a reference threshold for reporting, not as a gate used on its own to reject
an alternative. The gates remain zero canary leak (T-04), every intention preserved or explicitly
conflicted (AR-03), and crash scenarios ending consistent (T-13).

Rationale: the denominator is user-intent bytes and the numerator is protocol overhead, so the
ratio measures protocol cost rather than a user-visible outcome. The owner's declared targets
(threat model Q10) are local write latency, convergence and zero silent losses; no byte target was
declared. The misses recorded in increments 3 and 4 stand: no threshold, weight, scenario or
frozen rule is changed and no miss is re-labelled.

## What this note does not do

- It does not change any threshold, weight, scenario or frozen rule.
- It does not accept an ADR or select A, B or C.
- It does not alter the misses recorded in increment 3.
- It does not remove the CL-01 precondition for closing ADR-001/002/003.
- It is effective from 2026-11-30, with the rationale recorded above.
