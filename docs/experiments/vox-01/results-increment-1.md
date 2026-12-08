# VOX-01 increment 1: results (2026-12-08)

Executed under the [frozen rules](rules-increment-1.md); no rule or threshold was changed. Raw per-run records:
[`raw-increment-1/`](raw-increment-1/) (counts and timings only, no transcript text).

## Setup

| Item | Value |
|---|---|
| Machine | Intel Core 7 150U, 15.6 GiB RAM, Windows 11; Docker 29.8.0 (WSL2 6.18.33), VM 10 CPU / 6.8 GiB |
| Per transcription | `docker run --network none --read-only --memory 3g --cpus 2` (full line in each RAW header) |
| Code | `main` after #79; whisper.cpp run with `-t 2` to match `--cpus 2` |
| whisper.cpp | `ghcr.io/ggml-org/whisper.cpp@sha256:3035ceb84e41a5b80466faeb92fc154d3ed2325ccb6b17d1369bf5afbbe68597` |
| Vosk | 0.3.45, local image `sha256:0750c67692fd6686982c4587dc2fb6eb15fc57ae7e864db2e91c44e3d5c1031b` |
| TTS | piper-tts 1.9.0, `it_IT-paola-medium`, `en_US-lessac-medium` |
| Runs | 62 files × 3 repetitions × 2 conditions × 3 configurations = 1116 |

sha256 of the inputs:

```text
60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe  ggml-base.bin
1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b  ggml-small.bin
28a7fe5831ccb61ee31a8692a5576add58440cbb65195f7105e1cdf26f433a86  vosk-model-small-en-us-0.15 (sorted file tree)
8b6ee45265f99dfbc9e5831492325cd3be11b5e5bf892a0b7915bd2feabec3c5  vosk-model-small-it-0.22 (sorted file tree)
5efe09e69902187827af646e1a6e9d269dee769f9877d17b16b1b46eeaaf019f  en_US-lessac-medium.onnx
f9b8658aa8c01f8280aa88488f6e7643a639b6225a81514c40440a01f6364a20  it_IT-paola-medium.onnx
```

**The machine was shared** with other Docker jobs during the run, so timings are upper-bound observations, not a clean
benchmark. WER is not affected: the three repetitions of a file gave the same error counts.

## Accuracy and speed

Micro WER (errors / reference words, 31 files per language, canary included).

| Configuration | it clean | it noisy | en clean | en noisy | RTF median (clean / noisy) | RTF p95 | Cold wall p50 | Peak RAM (sampled) | Model size |
|---|---|---|---|---|---|---|---|---|---|
| Vosk small | 6.3% | 8.5% | 3.6% | 5.0% | 0.39 / 0.42 | 0.97 / 0.64 | 3.6 / 3.4 s | 242 MiB | 87 (it), 68 (en) MiB |
| whisper.cpp base | 24.1% | 27.4% | 1.4% | 1.8% | 1.36 / 1.23 | 1.94 / 1.83 | 4.2 / 4.0 s | 310 MiB | 141 MiB |
| whisper.cpp small | 12.6% | 14.1% | 0.7% | 0.4% | 5.47 / 3.52 | 9.10 / 5.16 | 15.0 / 9.4 s | 935 MiB | 465 MiB |

### WER by category (clean / noisy)

| Category | Vosk it | Vosk en | base it | base en | small it | small en |
|---|---|---|---|---|---|---|
| reminder | 0.0 / 7.9 | 0.0 / 0.0 | 27.0 / 34.9 | 1.4 / 1.4 | 12.7 / 17.5 | 1.4 / 0.0 |
| work | 3.0 / 3.0 | 3.0 / 4.5 | 18.2 / 16.7 | 1.5 / 1.5 | 10.6 / 12.1 | 1.5 / 1.5 |
| home | 0.0 / 0.0 | 9.5 / 16.7 | 20.8 / 22.9 | 0.0 / 0.0 | 4.2 / 4.2 | 0.0 / 0.0 |
| note | 14.5 / 14.5 | 1.6 / 1.6 | 25.8 / 33.9 | 0.0 / 1.6 | 21.0 / 22.6 | 0.0 / 0.0 |
| ambiguous | 13.6 / 18.2 | 0.0 / 0.0 | 31.8 / 31.8 | 0.0 / 0.0 | 9.1 / 0.0 | 0.0 / 0.0 |
| canary | 33.3 / 33.3 | 30.0 / 30.0 | 33.3 / 22.2 | 20.0 / 20.0 | 22.2 / 33.3 | 0.0 / 0.0 |

## Gate

| # | Condition | Result |
|---|---|---|
| 1 | Zero network use | **Pass**: every transcription ran with `--network none` |
| 2 | Zero crashes | **Pass**: 0 of 1116 |
| 3 | Spoken canary refused by `capture` | **MISS for Italian**: the marker word was transcribed in 0 of 18 Italian canary runs, so `capture` cannot refuse them. English: transcribed in 18 of 18 |
| 4 | Median inference RTF ≤ 1.0 | **Pass: Vosk small. Too slow: whisper.cpp base and small**, excluded from the recommendation on this machine |

Target (reported, not gated): clean micro WER ≤ 20% for the best configuration in both languages: **met** by Vosk small
(6.3% it, 3.6% en).

## What this shows, and does not

- On this machine and test set, Vosk small is the only configuration that passes the speed gate, and the most accurate
  one in Italian. whisper.cpp is more accurate in English.
- A textual marker is not a reliable control over spoken input. The domain refuses the word `canary` when the runtime
  writes it; it cannot refuse what was heard as something else. Real sensitive content has no marker at all, so voice
  capture must not be presented as a filter for it.
- TTS audio is cleaner than people. Human readings ([HT-09](../../handbook/tasks/HT-09-voice-capture.md)) are not done.
- Not measured: energy, a mobile device, the Arch box, longer recordings. Peak RAM is sampled and can miss spikes.

## Not decided

No STT runtime is chosen. This is evidence for ADR-009, which stays `proposed` until the owner accepts it.

## Method fixes made before this run (#78, #79)

No run had been recorded, so these are code corrections, not rule amendments: Vosk output was unreadable by the parser;
the noisy set was not at 20 dB SNR (now measured at 20.0 dB); a run without timings printed `ok` on the speed gate; the
spoken marker `canary` written without hyphen passed `capture`.
