# AI-01: a second real runtime through the gateway (2026-12-25)

Question (ADR-008): does the same contract hold with a real model behind it, not only with the rules and with fakes?

## Run

`run --runtime r0 --reps 1`, then `run --runtime r3:qwen2.5:3b --reps 1` on `golden/intent-v1.jsonl`, prompt `p1`, code at
`3f07749`. Ollama in Docker, 6 CPU threads, digest `357c53fb659c`, on a shared machine. After 20 answers the Ollama
container was stopped on purpose, to see what a runtime that dies in the middle becomes.

## Result

| What was asked of the gateway | Observed |
|---|---|
| The rules behind the same contract | 117/124, 0 dangerous, as on 2026-11-27 |
| An unusable answer creates nothing (C-02, C-03) | 12 of 20 refused: 6 without evidence, 5 with an impossible time, 1 with evidence not in the text |
| A runtime that fails is an error, never a success (R-07) | The call in flight and the 103 after it: all errors, no proposal |
| No silent change of runtime | None: the failed calls were not sent anywhere else |

The model passed 0 of the 20 cases: 12 refused, 8 wrong and not refused. Of these, 4 were dangerous (3 wrong days or instants, 1 wrong date role): well formed, with real
evidence, so no deterministic check could refuse them. None of the 20 is a critical case, so the formal gate was not
reached; the result agrees with the [message set](rules-messages-v1.md), where the same model fails.

## What it says

- The contract and the validator hold with two real runtimes that have nothing in common.
- The validator stops malformed answers, **not wrong ones**. Whatever model is used, a person confirms every date.

## Limits

One repetition and 20 cases instead of five and 124: enough for the contract, not a score of the model. No cloud runtime:
the routing of consent and of `canary` cases is still tested with fakes only. Latency is not comparable with other runs.
