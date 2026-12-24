# ADR-012 — Native clients versus cross-platform

- Status: proposed (Flutter + Rust core trial in progress since 2026-12-10)
- Date: 2026-11-07
- Owner: Principal Engineer (area owners per [GOVERNANCE](../../GOVERNANCE.md))
- Requirements: AR-02, AR-14, R-08

## Context

iOS SwiftUI + Android Compose (provisional) versus Flutter / React Native, with an optional Rust core (report §4.1).

## Alternatives considered

A. Native SwiftUI + Compose.
B. Flutter or React Native.
C. Rust core + native shells.

## Evaluation method

Spike CL-01: share-sheet text/PDF → persist locally → structured proposal → confirm/cancel → sync → network-error handling. Compare effort, stability, accessibility, perceived latency, storage and debuggability. Pick the first platform from the devices actually available.

## Decision

**Pending.** Not ratified before the evaluation above produces reproducible evidence (report §14.2).

**Trial in progress (owner, 2026-12-10, MVP-1 in the [roadmap](../roadmap.md)):** alternative B, **Flutter**, with the
existing Rust core behind `dart:ffi`, is the one client built for the reduced CL-01 run. Reasons: one UI for
iOS and Android with one developer, and the domain rules stay in Rust (`regia-domain`) instead of being rewritten per
platform. This ADR becomes `accepted (trial)` only when **both** the reduced run has recorded its metrics **and** the
14-day daily use (handbook task HT-10) is done; until then nothing outside `apps/mobile` may depend on Flutter.

The binding is one C function, JSON in and JSON out (`regia_call`, and `regia_free` for its result), read with
`dart:ffi`: no code generator, no `flutter_rust_bridge`, and an `unsafe` surface small enough to review by eye. The
bridge crate `regia-mobile` lives in `apps/mobile/rust`; it is a workspace member, so the Rust gate (fmt, clippy, tests,
`cargo deny`) covers it, but it does not inherit the workspace lints: it sets `unsafe_code = "deny"` and allows it
on the two `extern "C"` functions only. The workspace `forbid` stays untouched, and `core/` never depends on it.

Owner decision (2026-12-11, delegated to the principal engineer): the trial is built *into* the shared gate. The CI
gate runs a `mobile` step (Dart format, analyze, tests) and `regia-mobile` is a workspace member, so the trial cannot
rot unchecked. Both are removed together with `apps/mobile` if the trial is reopened; nothing in `core/` changes.

Constraint: never claim multi-platform support before a tested build.

## Evidence

First signs only: on an Android 14 emulator the release app captured, reminded with the app closed and after a reboot,
backed up, restored and exchanged text with other apps (2026-12-24, synthetic data). On 2026-12-24 also the family against the real relay,
with one lost-reminder defect found and fixed ([roadmap](../roadmap.md)). Signed APK 0.10.2: 52 MB for two ABIs. No real
phone, no iPhone, and the other CL-01 metrics are not measured.

Experiment plan: [CL-01](../experiments/CL-01-client-comparison.md) (planned, not executed); reduced run for
MVP-1 defined there, not executed.

## Consequences

For the trial: Flutter and Dart exist only in `apps/mobile`; the domain rules, the due-date proposal and the store stay
in Rust. Android is built and tested first; iOS is claimed only after a tested build on a Mac with Xcode. The CI gate
gains a Flutter step. If the trial is reopened, only `apps/mobile` is thrown away.

## Migration / rollback

To be filled when the decision is taken.

## Residual risks

To be filled when the decision is taken.

## Conditions to reopen

For the Flutter trial: local notifications not delivered reliably in the background on either platform; more than 1
crash per 100 scripted runs; accessibility issues of high severity that the framework cannot fix; the Rust binding
costing more than writing the logic twice; no tested iOS build once the Mac is available.
