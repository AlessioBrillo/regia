# Regìa mobile (MVP-1)

Write or dictate a note; the app proposes the reminder it reads in it ("domani alle dieci"), you confirm, change or
discard it, and a local notification fires at that time. Everything stays on the phone: no account, no network
permission in release builds, no backup. This client is the reduced CL-01 run of the ADR-012 trial
([roadmap](../../docs/roadmap.md), decision of 2026-12-10).

## Layout

| Path | What |
|---|---|
| `rust/` | `regia-mobile`: the C ABI over `regia-app`, one JSON call (`regia_call`) and its free. A workspace member, so the Rust gate covers it; `unsafe` is allowed on those two functions only |
| `lib/regia.dart` | `dart:ffi` binding and the JSON protocol |
| `lib/reminders.dart` | Local notifications, always rescheduled from the core's list |
| `lib/main.dart` | The UI (Italian) |
| `scripts/` | Builds in Docker: the Rust library for Android, and the release APK |

## Build and run

```sh
sh apps/mobile/scripts/build-apk.sh        # release APK, arm64 phones and x86_64 emulators
adb install -r apps/mobile/build/app/outputs/flutter-apk/app-release.apk
```

For a debug run on a device: `sh apps/mobile/scripts/build-rust-android.sh`, then `flutter run` in `apps/mobile`.
Checks: `flutter analyze` and `flutter test` (the tests use a fake core, no native library needed).

The builds run in Docker because native `cargo` build scripts and Flutter's release `gen_snapshot` are blocked by
Application Control on the development machine.

## iOS (not supported yet)

Not built or tested: iOS is claimed only after a tested build on a Mac with Xcode (ADR-012). The missing steps:
`cargo build -p regia-mobile --release --target aarch64-apple-ios`, link `libregia_mobile.a` into the Runner target
with `-force_load` so `regia_call` survives dead-code stripping (Dart looks it up with `DynamicLibrary.process()`),
then `flutter build ios`.

## Limits

- Reminders are absolute instants; after travelling to another time zone they fire at the original zone's time
  (WF-05). A proposed time keeps its wall clock across a daylight-saving change.
- A proposed but unconfirmed time is listed at the capture-time offset, so across a daylight-saving change the
  list may show it one hour off until it is confirmed; the review sheet shows the intended wall clock.
- Losing the phone loses the notes: no sync and no backup in MVP-1.
- An unreadable line in the store stops every write and is kept, never dropped.
