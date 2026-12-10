# VOX-01 — Voice capture (local, offline speech-to-text)

Status: **increment 1 executed 2026-12-08 ([results](vox-01/results-increment-1.md)); gate 3 missed for Italian; human readings pending.** Rules: [`vox-01/rules-increment-1.md`](vox-01/rules-increment-1.md).
Feeds ADR-009 (providers and runtimes) and AR-16 (one capture surface, voice or text). Owner: @AlessioBrillo.

Scheduling: the owner opened this card on 2026-12-06, **before** the AI-01 R3/R4 runs, because voice is what makes the
slice usable by a person. AI-01 increment 1 stays open; this does not close or replace it.

```text
ID / version / owner:            VOX-01 / v1 (increment 1 executed) / @AlessioBrillo
Technical question:              Can a local, offline speech-to-text runtime turn short Italian and English voice notes
                                 into text accurate and fast enough to feed the existing capture -> review -> cited
                                 query slice, without the audio leaving the device?
Linked vision requirement:       AR-16 (voice or text input); AR-04, AR-05; R-17 (voice leaks or is wrongly transcribed)
Initial hypothesis/alternatives: A  whisper.cpp, multilingual models `base` and `small`
                                 B  Vosk, small Italian and small English models
                                 No alternative is preferred. Cloud STT is out of scope for this card.
Relevant threat model:           Audio and transcripts are sensitive derived data (docs/threat-model, T-14)
Reproducible setup:              Docker containers with `--network none`; images and models pinned by digest/sha256
                                 in the RAW; CPU only; machine and limits recorded per run
Method and test inputs:          62 synthetic scripts (golden/scripts-v1.jsonl), rendered with an offline TTS in two
                                 conditions (clean, noisy); plus human readings of the same scripts (metric only)
Metrics collected and units:     WER (%), inference RTF (s/s), cold wall time (s), peak RAM (MiB), model size (MiB)
Raw results and repetitions:     1116 runs, 3 per file; vox-01/raw-increment-1/
Failed cases / limits:           Italian spoken canary not detected; whisper.cpp too slow; shared machine
Effect on requirements:          AR-16 feasible with local STT; R-17 stays open
Decision: adopt/trial/defer/reject:  None
Linked ADR:                      ADR-009
Conditions that would reopen:    A runtime or model release changes the figures materially; real device audio behaves
                                 very differently from TTS and human readings of synthetic scripts
```

## What the slice does with the result

The spike writes a transcript file: `{audio_sha256, runtime, lang, segments: [{start_ms, end_ms, text}]}`. The domain
example `capture --transcript` (#76, #78) turns it into a `Source` of kind `voice` and a task whose citation carries a
time span. Since #85/#88, `extract` proposes a due date from the transcript (`norm-1` rewrites spoken numbers, then R0)
for a person to confirm, and `act` schedules the reminder at that date. The text transcript stays the auditable
intermediate; the audio is never copied into the store.

## Out of scope

Microphone access (needs a client, CL-01), streaming or live captions, speaker identification, wake words, cloud STT,
text-to-speech as a product feature (TTS is only used to build the test set).
