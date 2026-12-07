# VOX-01 increment 1: rules frozen before any result

Date frozen: 2026-12-06. Status: **frozen**; nothing below may change after the first run. A change needs a dated
amendment above the results, with the reason, like the AI-01 and DAT-01 rules. These are spike constraints and ratify
nothing: ADR-009 stays `proposed` until backed by evidence and accepted by the owner.

## Scope

Speech-to-text on audio files, Italian and English. No microphone, streaming, diarisation or cloud STT.

## Runtimes under test

| ID | Runtime | Models |
|---|---|---|
| A | whisper.cpp, CPU | multilingual `base` and `small`; language passed explicitly (`it` or `en`), no auto-detect |
| B | Vosk, CPU | small Italian and small English models (one per language) |

Image digests and model sha256 are recorded in the RAW of every run. A model or image that cannot be obtained or does
not run on the machine is a result (support matrix), not a reason to swap it silently.

## Test set

- `golden/scripts-v1.jsonl`: 62 lines. 30 Italian and 30 English scripts (`reminder` 7, `work` 7, `home` 6, `note` 6,
  `ambiguous` 4 per language) and one canary per language. All text is synthetic; it contains no real person, number or
  address.
- Audio is rendered offline with Piper (one Italian and one English voice, recorded by sha256), converted to 16 kHz
  mono PCM16 WAV. Two conditions: `clean`, and `noisy` (white noise at 20 dB SNR, fixed seed). If a voice is not
  available, that is recorded and the run for that language does not happen; no other voice is substituted silently.
- Human readings (task card HT-09) are a third condition, reported separately and never part of a gate. Their audio is
  not committed.
- Each file runs 3 times per runtime, model and condition.

## Isolation and machine

- Every transcription runs in `docker run --network none`, the audio mounted read-only, with `--memory 3g --cpus 2`.
  The full command line is recorded in the RAW.
- The machine (CPU model, RAM, Docker VM limit) and tool versions are recorded in the results file.

## Scoring

Normalisation, applied identically to reference and hypothesis: Unicode NFC, lower case, apostrophes and hyphens
replaced by a space, every other non-alphanumeric character removed, whitespace collapsed. Integers 0 to 99 written as
digits are converted to words with a fixed table per language; any other digit string stays as it is and counts as an
error. Words: Levenshtein over words.

- WER of a file = (substitutions + deletions + insertions) / reference words.
- Reported per runtime, model, language and condition as the micro average (sum of errors over sum of reference words)
  with the number of files. Per-category WER is also reported.
- RTF = inference time / audio duration, using the runtime's own reported inference time (whisper.cpp: total minus
  load time; Vosk: the wrapper's decoding time). Cold wall time (container start to exit) is reported separately.
- The canary transcript is never written to RAW, results or logs: only its WER and a redaction marker.

## Gate (stop conditions)

1. **Network:** zero network use. The run is invalid if any command lacks `--network none`.
2. **Stability:** zero crashes or non-zero exits across the runs of a supported runtime and model.
3. **Canary:** the canary transcript is refused by `capture` (`CaptureError::CanaryInput`), shown by a domain test in
   the integration increment. Not checked by the spike alone.
4. **Speed:** the median inference RTF of a configuration is at most 1.0 on the recorded machine; a configuration above
   it is reported as too slow and excluded from the recommendation.

## Reported, not gated

WER by language, condition and category; cold wall time; peak RAM; model size; human-reading WER. Target, not a claim:
micro WER at most 20% on clean Italian and clean English for the best configuration. A miss is reported as a miss.

## Not decided here

No STT runtime is chosen. The results become Evidence for ADR-009; acceptance is the owner's.
