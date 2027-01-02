# Regìa mobile

Write or dictate a note; the app proposes the reminder it reads in it ("domani alle dieci"), you confirm, change or
discard it, and a local notification fires at that time. A note that reads as a shopping list ("comprare latte, pane
e uova") is offered as list items; when you tick items off, the app learns how often you buy them and proposes
putting them back, never adding them on its own. No account. Data stays on the phone, except what the person shares
with a family circle (sealed to its members, through a relay that holds ciphertext only), an encrypted backup they save
themselves, and a note they send to another app. The release build has the network permission for the family circle
alone. This client is the reduced CL-01 run of the ADR-012 trial ([roadmap](../../docs/roadmap.md), decisions of
2026-12-10 and 2026-12-11).

## Layout

| Path | What |
|---|---|
| `rust/` | `regia-mobile`: the C ABI over `regia-app`, one JSON call (`regia_call`) and its free. A workspace member, so the Rust gate covers it; `unsafe` is allowed on those two functions only |
| `lib/regia.dart` | `dart:ffi` binding and the JSON protocol |
| `lib/reminders.dart` | Local notifications, always rescheduled from the core's list |
| `lib/main.dart`, `lib/home.dart` | Entry point and the UI (Italian) |
| `scripts/` | Builds in Docker: the Rust library for Android, and the release APK |

## Build and run

```sh
sh apps/mobile/scripts/build-apk.sh        # release APK, arm64 phones and x86_64 emulators
adb install -r apps/mobile/build/app/outputs/flutter-apk/app-release.apk
```

### An APK for testers

Once, create the release key outside the repository, and back the folder up (a lost or different key means testers
cannot update over the version they have):

```sh
sh apps/mobile/scripts/make-keystore.sh    # writes ~/.regia-signing (or $REGIA_SIGNING_DIR)
```

A phone that has a debug-signed build (any APK built before the key existed) must uninstall it before installing a
release-signed one, and uninstalling erases its notes: save an encrypted backup first (button at the top of the home page).

`build-apk.sh` then signs with it; without it the APK is debug-signed and the script warns. Give testers the
[install guide](../../docs/handbook/install-android.md) and run the [HT-11](../../docs/handbook/tasks/HT-11-tester-trial.md)
trial.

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
- Losing the phone loses the notes unless a backup was saved (MVP-5b): a sealed file that only the recovery code opens, with the
  code kept by the person. A restore needs a fresh install, and the family is joined again with a new invite.
- An unreadable line in the store stops every write and is kept, never dropped.
