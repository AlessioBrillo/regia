# ADR-009 — On-device and cloud AI providers and runtimes

- Status: proposed (waiting for the AI-01 runs)
- Date: 2026-11-07
- Owner: Principal Engineer (area owners per [GOVERNANCE](../../GOVERNANCE.md))
- Requirements: AR-09, AR-10, R-07, R-08

## Context

Candidates: Apple Foundation Models, ML Kit / Gemini Nano, open-weight runtimes (llama.cpp, ONNX Runtime) and cloud providers in the EU or global. No runtime is assumed available on every device.

## Alternatives considered

Per task family (report §4.8 table): rules and small classifiers, OCR + structured extraction, cited Q&A, planning, sensitivity classification, voice, routine forecasting.

## Evaluation method

Golden datasets per task, including easy, ambiguous, adversarial and out-of-distribution cases. Measure correctness, dangerous errors, citations, p50/p95 latency, cost and resources per correct result, memory, energy, offline operation and provider retention.

## Decision

**Pending.** Not ratified before the evaluation above produces reproducible evidence (report §14.2).

Constraint: publish a device/OS support matrix and a deterministic fallback.

## Evidence

Voice only: [VOX-01 increment 1](../experiments/vox-01/results-increment-1.md) (2026-12-08). On one desktop with TTS audio,
Vosk small passed the speed gate and whisper.cpp base and small did not; a spoken canary was not detected in Italian.
Intent extraction: the R0 deterministic baseline only
([results 2026-11-27](../experiments/ai-01/results-increment-1-r0-2026-11-27.md)); R3/R4 not run. Since 2026-12-10 the
demo slice proposes a due date from a captured note with `norm-1` + R0 (offline, deterministic) and a person confirms
it: that is the deterministic offline path of report §6.1, not a runtime choice.

Chat messages, 2026-12-24 ([rules and results](../experiments/ai-01/rules-messages-v1.md)): the rules pass 33 of 40 messages
kept aside with no confident wrong time. On a CPU `qwen2.5:3b` passes 1 of 40 with 25 wrong times, and `qwen2.5:1.5b` gave 8
in its first 12: small open models are out for this task with this prompt. The cloud candidates are not measured.

Copying instead of counting, 2026-12-28 ([rules and results](../experiments/ai-01/rules-messages-v2.md)): the local models above
were asked to compute dates. A new set and prompt ask a model only for the words that say when, and code computes the
date. The rules alone pass 24 of 40 messages kept aside; no model has been run on it yet.

## Consequences

To be filled when the decision is taken.

## Migration / rollback

To be filled when the decision is taken.

## Residual risks

To be filled when the decision is taken.

## Conditions to reopen

Not decided yet. A model replaces the rules only if it beats them on a golden set written after the rules, with
zero dangerous errors; otherwise the rules stay. The existing set was written close to the rules and only sets the floor.
