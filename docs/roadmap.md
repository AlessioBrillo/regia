# Roadmap

Defined by technical outcomes and gates, not promised dates (report §13). A gate is a stop condition.

## Gates

| Gate | Output | Do not proceed if |
|---|---|---|
| **G0 — Verifiable baseline** *(closed 2026-11-08)* | Traced technical requirements, initial threat model, core entity schema, benchmark plan, preliminary policies, open ADRs | Source of truth, data classification, circles or risk scenarios are ambiguous |
| **G1 — Compared foundations** *(current)* | Decisions backed by tests on storage/sync, policy engine, key management, client strategy, workflow runtime | The system cannot explain who sees what, how a workflow resumes and how duplication is avoided |
| **G2 — Integrated vertical slice** | Capture → provenance → review → object → cited query → action proposal → approval → reminder → audit, with offline and circles | Critical bypasses, silent loss, false success claims, or no tested recovery remain |
| **G3 — Restricted pilot** | Controlled release on declared devices and scenarios, support and exit procedure | Participants do not understand data/access/limits, or revocation and recovery are unreliable |
| **G4 — Progressive extension** | Further modules and connectors on validated platform capabilities | An extension bypasses platform controls or lacks its own risk test |

## Work packages (report §7.1)

`WP0` requirements and measures → `WP1` domain and provenance (in parallel with spikes `WP2` offline/sync, `WP3`
policy and membership, `WP4` AI gateway/evaluation) → `WP5` durable workflows → `WP6` media/capture → `WP7` vertical
slice → `WP8` hardening and real trials. Do not consolidate the full backend before the sync, policy and workflow
spikes. The first real integration must be read-only or low-risk, with test accounts and minimal scopes.

## G0 checklist

- [x] Requirements AR-01..AR-15 each with verification method and owner
- [x] Threat model completed (plaintext map, T-01..T-13): baseline; open cells are decisions for ADR-004/005
- [x] Core entity schema v0 and contract suite (`core/domain`, logical schema, not a storage decision)
- [x] Benchmark plan DAT-01 and experiment cards for CL-01, CRY-01, policy and workflow spikes (plans; none executed)
- [x] Answers to the open questions (above)
- [x] ADR-001..012 each either accepted with evidence or explicitly scheduled ([ADR index](adr/README.md))

## G1 checklist

- [x] Policy engine: POL-01 executed; ADR-005 deferred on 2026-12-27, with Cedar to start from
- [ ] Storage and sync: DAT-01 executed (increments 1-4, no alternative rejected) → ADR-002, ADR-003 still `proposed`. The owner recorded the S-08 interpretation on 2026-11-30 ([note](experiments/dat-01/decision-s08-byte-criterion.md)): the byte ratio is a reported metric with a known limit, not a gate on its own; the recorded misses stand. CL-01 is still a precondition (then ADR-001). Increment 4 removed the JSON measurement artefact for B.
- [ ] Key management: CRY-01 → ADR-004 (reduced run, trial accepted 2026-12-14; a review by a cryptographer before outside families)
- [ ] Client strategy: CL-01 → ADR-012 (Flutter + Rust core in trial for MVP-1 since 2026-12-10, reduced run pending)
- [ ] Workflow runtime: WFE-01 → ADR-007 (deferred 2026-12-24, no valid evidence yet)
- [ ] AI gateway and runtimes: AI-01 (R0 executed 2026-11-27; `messages-v1` 2026-12-24: rules 33/40 on the messages kept aside, local models of 1.5B and 3B fail the gate, cloud models wait for a key); voice: VOX-01 increment 1 executed 2026-12-08; since 2026-12-10 a voice note becomes a confirmed reminder in the demo slice (R0 as the offline path, no runtime chosen); human readings (HT-09) pending → ADR-008, ADR-009
- [ ] Backend shape: ADR-006 (deferred 2026-12-24: the blind relay is enough for now)

## Owner answers to report §14.3 (2026-11-08)

Recorded in detail, with the experiment that verifies each, in
[`docs/threat-model/README.md`](threat-model/README.md#owner-decisions-2026-11-08-15).

1. Devices: Windows 11 desktop, a recent Android phone, a recent iPhone with a Mac (Xcode), the Arch Linux box
   ([CL-01](experiments/CL-01-client-comparison.md)).
2. Identity: passkey plus email (recovery, notifications); test accounts.
3. E2EE: mandatory first for the sensitive subset.
4. Hidden from the operator: sensitive content and private keys; routing metadata is a residual risk.
5. Revoked member returning online: quarantine on device plus admin review, never silent loss.
6. First-slice integrations: none, synthetic data only.
7. Scale: 1 person, 2-5 devices.
8. Backend: self-hosted on the Arch box, logs readable only by the owner.
9. Excluded from the pilot: health, minors, finance, credentials, ID documents.
10. Targets: local write p95 < 50 ms, convergence p95 < 5 s with 5 clients, 0 silent losses.

## Owner decision on scope (2026-11-15)

The vision is wider than families: one capture surface (voice or text) for work, home, notes, reminders and
commitments, filed automatically into well-separated areas, retrievable visually and by asking questions like to an
expert secretary. It should later replace agile ceremonies in structured organisations. Placement: personal and family
use stays the pilot (G3); organisations (AR-17) and agile as derived views (AR-18) belong to **G4**, and must reuse
the same policy engine and source of truth. AR-16 is the G2 slice target. Nothing in the G3 pilot perimeter changes.

## Owner decisions (2026-11-19)

- **Area is not a circle.** An *area* (work, home, project…) is "where it is filed"; a *circle* is "who can see it".
  Independent dimensions. One primary area per object, proposed by the model with evidence (`Assertion::Proposed`) and
  confirmed by the user; the list of areas is user-defined with a suggested starter set. Scope of AI-01 increment 2,
  not of increment 1 (its rules are frozen).
- **Voice** gets its own card, VOX-01, opened right after AI-01 increment 1 closes; the text transcript stays the
  auditable intermediate.
- **AI-01 runs:** R3 (Ollama) on the Arch box; R4 (Mistral EU) with synthetic input only, key from the environment.
  The router still blocks canary, `restricted` and `secret` cases from any cloud runtime.

## Owner decision (2026-12-06)

[VOX-01](experiments/VOX-01-voice-capture.md) is opened before the AI-01 R3/R4 runs, because voice is what makes the slice
usable by a person. AI-01 increment 1 stays open. The STT runtime is not chosen: whisper.cpp and Vosk are compared.

## Owner decision (2026-12-10): MVP-1 "Regìa in tasca"

To get a version a person actually uses every day, the owner takes a **fast path through ADRs** instead of waiting for
all of G1:

- **Scope:** capture (text, plus the OS keyboard dictation) and personal reminders on the phone. The note becomes a
  task, the due date is proposed with evidence (`norm-1` + R0) and confirmed by the person, and a local notification
  fires at that time. One person, one personal circle, everything on the device: no backend, no cloud, no sync.
- **Data:** the owner's own real data is admitted **on the owner's device only**. The categories excluded in answer 9
  (health, minors, finance, credentials, ID documents) stay excluded, and no content leaves the phone. Answer 6
  (synthetic data only) still holds for anything shared, for CI fixtures and for the G3 pilot.
- **Platforms:** iOS and Android, as a **trial** of Flutter + the Rust core (ADR-012, reduced CL-01 run). Android is
  built and tested first; iOS support is not claimed before a tested build on a Mac with Xcode.
- **Unchanged:** sync (ADR-002/003), keys (ADR-004), workflow runtime (ADR-007) and AI runtimes (ADR-008/009) stay
  open. VOX-01 stays open: the OS dictation replaces an in-app STT engine for now.
- **Next increments, in order:** lists (shopping) with recurrences, areas and cited search in the app, sync between one
  person's devices, a family circle with E2EE, read-only calendar then scheduling, place-based reminders, local or
  cloud models (AI-01 R3/R4).

## Owner decision (2026-12-11): MVP-2 "La spesa che si ricorda"

The next increment after MVP-1, and the first one other people use:

- **Scope:** shopping lists on the phone. A captured note that names things to buy becomes list items, after the
  person confirms them. Ticking an item off records a purchase. Once there are at least three purchases of an item,
  the rules **propose** putting it back on the list when it is usually due, with the evidence ("di solito ogni N
  giorni"). The person accepts it or skips it, and a nudge is never a confirmed reminder. A list item is a `Task` in a
  user-confirmed "Spesa" area; no new entity and no new storage.
- **Testers:** a few invited people (at most five) install the APK the owner gives them, and each uses it alone on
  their own phone. Each tester's real data is admitted **on that tester's device only**, under the same exclusions
  as answer 9. Nothing is collected from testers' devices; feedback is a questionnaire with no note content
  ([HT-11](handbook/tasks/HT-11-tester-trial.md)). Answer 6 (synthetic data only) still holds for the repository,
  CI, fixtures and the G3 pilot. This is a limited circle of informed participants under the
  [real data gate](risk-register.md#real-data-gate-report-111), not the G3 pilot.
- **Unchanged:** no backend, no sync, no sharing between people (ADR-002/003/004 stay open). A list shared in a family
  and place-based reminders come with the family-circle increment.

## Owner decision (2026-12-14): MVP-3 "La famiglia in regìa"

The next increment after MVP-2, and the first one where people work together:

- **Scope:** one family circle of 2 to 5 people, each on their own Android phone. The shopping list is shared, and a
  confirmed reminder can be assigned to a member. Content is end-to-end encrypted and travels through a self-hosted
  relay that stores ciphertext only. Personal notes never leave the phone.
- **Trial paths,** taken like the MVP-1 one: ADR-003 and ADR-004 may move to `accepted (trial, MVP-3)`, ADR-002 and
  ADR-006 stay `proposed` with a note; all only with the reduced [CRY-01](experiments/CRY-01-group-keys-membership.md) run (cases K-01..K-04, K-07,
  K-08, K-10, K-11) on top of the DAT-01 results. The choices under trial:
  - keys: each operation is signed with the author's Ed25519 device key and encrypted with `age` (X25519) to the
    current members. No group key: removing a member means no longer encrypting to them. More than five members,
    organisations or a library advisory reopen it in favour of MLS;
  - sync: the device store stays the truth on the device; shared changes are operations ordered by the relay. A
    concurrent edit is resolved by that order and stays **visible**, never silent. Collaborative text reopens it;
  - backend: a blind relay (`backend/relay`), not the ADR-006 modular monolith, which stays pending;
  - joining: the person who creates the circle sends an invite code; the newcomer shows a verification code that the
    admin compares in person or by voice before approving. Only the admin changes the membership.
- **Devices:** a lost phone is replaced by a new join; the admin's device publishes a snapshot of the shared state to
  the current members. A removed device keeps its unsent changes in quarantine (answer 5).
- **Notifications:** local only, after a sync (on open, on return to the app, after a change and on pull-down). No
  third-party push service. A periodic background sync is **not built**: it needs a new dependency the owner has
  not yet approved.
- **Data:** each member's real data is on the members' devices, and on the relay only as ciphertext, under the same
  exclusions as answer 9. A limited circle of informed participants, not the G3 pilot. Answer 6 (synthetic data only)
  still holds for the repository, CI and fixtures.

## Owner decision (2026-12-15): MVP-4 "Regìa sempre presente"

The next increment after MVP-3. Two limits stop a family from using it for real: a shared change reaches a phone only
if its app is open, and nothing reminds a person at the shop. This increment removes both:

- **Scope:** (1) each phone of a family circle syncs by itself while the app is closed (periodic job, about every 15
  minutes, the Android minimum) and shows a notification for what is new for that person; (2) a person saves up to 5
  **places** ("Esselunga") by standing there, and when they enter one with a non-empty shopping list, the phone says
  so ("Sei vicino a «Esselunga»: in lista latte, pane e altre 2"). The notice comes at once from the list as it is;
  the phone then syncs and repeats the notice if something changed, because the system gives the callback only a
  few seconds.
- **Data:** places are coordinates **on the phone only**, per device, never synced, never in the relay, never in a
  log. The relay sees nothing new. No map, no geocoding, no external service: a place is saved by being there.
  Background location is requested only when the person adds the first place, with an explanation; if refused,
  everything else works. Same exclusions as answer 9. A limited circle of informed participants, not the G3 pilot.
- **Dependencies** (owner delegated the choice, 2026-12-15; `apps/mobile` only, `core/` untouched): `workmanager`,
  `native_geofence`, `geolocator`. Each is checked for licence, maintenance and `minSdk` before it is added.
- **Unchanged:** ADRs 002/003/004/006 stay as in MVP-3. No domain change: a place is not an entity of the core.
- **Not in this increment:** reminders tied to a place that are not shopping, calendar, agenda, models (AI-01 R3/R4),
  iOS, third-party push. Next candidates: read-only calendar and agenda, then the AI runtimes.

## Owner decision (2026-12-19): a consumer product

- **Goal:** Regìa is to become a consumer product ([hypothesis](product/hypothesis.md), not validated).
- **Principle §1.4** keeps governing technical choices: privacy before conversion, no advertising, no sale of data.
  Price, stores and go-to-market live in `docs/product/`.
- **Cloud AI** is allowed only with explicit consent; the provider is chosen by measuring quality against price on
  synthetic data. This replaces "no content leaves the phone" only when it is built: the threat model, the risk
  register and the onboarding change in the same increment as the code.
- **Unchanged:** the excluded categories of answer 9; G3 (restricted pilot) before any store release; ADRs stay as
  they are until their experiments say otherwise.

## MVP-5a (2026-12-21): one sentence, several things

- **Scope:** a sentence such as "domani alle 9 chiamare l'idraulico, compra latte e pane, Marco ritira il pacco venerdì"
  is read as parts (`parts-1`, now `parts-2`, rules, on the device): each part is a verbatim stretch of the input and goes through the
  existing note flow, and the person confirms them together. A member named in a part is proposed as its assignee.
- **Unchanged:** no model runtime and no cloud (ADR-008/009 stay `proposed`), no new entity, no change to what leaves
  the phone. A model replaces the rules later behind the same split.

## MVP-5b (2026-12-22): a backup the person can always recover

Nobody entrusts real data to an app that loses it with the phone (R-20). The owner asked for the safest way that stays
recoverable:

- **Scope:** one sealed file with the person's identity, notes and audit, saved where they choose (Drive, Downloads,
  a computer). It is sealed with `age` post-quantum to a **recovery key**: the app generates it, shows the private
  code once and keeps only the public half, so a backup needs no code and only the code opens one, on any phone.
  A backup is allowed only after the person typed the code back. A restore needs a fresh install, checks everything
  before writing and keeps the same code working on the new phone.
- **Left out on purpose:** the family (a copy of a device's private keys would be a second device pretending to be
  the first; a new phone joins with a new invite) and the saved shops (coordinates stay on one phone, R-28).
- **No passphrase and no keystore key:** a chosen passphrase is weak, and a key in the phone's keystore is lost with
  the phone. The code is a key: lose it and nobody can open the file (R-29).
- **Dependency:** `file_picker` (MIT, `minSdk` 21) in `apps/mobile` for the system save and open dialogs. `core/`
  gains no dependency: the sealing lives in `regia-share` next to the family's `age` use.
- **Not in this increment:** a copy on the relay, scheduled automatic backups, iOS.

## MVP-6 (2026-12-23): the loop is closed

A part with a day and no time is proposed at 09:00, marked as the app's choice and editable before the person
confirms. A member named in a sentence is proposed as its assignee. Who assigned a reminder is told when it is done or
deleted. Reminder notifications offer "Fatto" and "Tra un'ora". A recurring phrase asks instead of becoming a single
reminder; recurrences come next. No change to what leaves the phone. The code stays Apache-2.0: the product sells the
service.

## MVP-7 (2026-12-23): a home that says what to do today

The first tab groups notes as late, today, tomorrow, later, without a date and given to others. A tick, a purchase or a
deletion can be undone; the words of a note can be corrected; the last 50 notes done are listed and can be opened again.
The welcome page is shorter and an empty home offers a sentence to try. A reopened or corrected shared task travels as
its new state without a new kind of event, so the family format does not change.

## MVP-8 (2026-12-23): reminders that repeat

"Ogni lunedì alle 9", "ogni 2 settimane", "tutti i giorni" are proposed as a series and confirmed by the person; day,
week, month and year can also be set by hand. What a plain step cannot say ("ogni giorno tranne la domenica", "lunedì e
giovedì") is asked, never guessed. A turn nobody ticked stays open as late and the next ones still ring; once ticked, the
task moves to the first turn to come, so nothing piles up. The series is counted from its first time: moving one turn or
a short month does not shift the others. The next turn is computed on the phone, which knows its time zone.

Before the frozen R0 rules, `pm-1` reads "domani sera alle 10", "alle 10 di sera" and "stasera alle 8" as evening hours;
until now they were proposed for the morning or not at all.

A repeating task carries a new optional field; every other object is unchanged. A phone with an older app skips the
family update that contains one, so all the phones of a family are updated together. No older app is in use yet.

### First run on Android (2026-12-24, emulator, Android 14)

Release APK 0.8.1 on an x86_64 emulator, synthetic data. Worked: the one-sentence flow, a reminder with the app closed,
"Fatto" and "Tra un'ora", a reminder after a reboot without opening the app, encrypted backup and restore on a wiped app.
Found: without the "Sveglie e promemoria" permission a reminder has a window of up to an hour, and if the permission is
taken away the next reboot lost every reminder until the app was opened. An hourly background job now plans them again.
Not covered: a real phone (battery savers, makers' limits), the family, places, iOS.

## MVP-9 (2026-12-24): ready for a first real person

Everyday family logistics (visits, school, bills) are admitted on the phone and in the encrypted family circle; medical
reports and diagnoses, passwords, account or card numbers and identity documents stay excluded, and none of this
logistics goes to a cloud model before a targeted review. This replaces answer 9 for the MVP app. Text shared from
another app fills the capture field and is never stored without the person; a note can be sent out through the system
share sheet, which leaves Regìa's encryption and says so. After this increment no new features until one person has used
the app for 14 days. The relay goes to an EU VPS; the price is decided after the trial.

## MVP-10 (2026-12-24): from a message to a thing done

A probe of 26 synthetic family sentences found confident wrong times and lost dates, so understanding comes before the
first tester. Until one person has used the app for 14 days, only work on this promise proceeds: reading messages, the
measure of cloud models on synthetic sentences ([rules](experiments/ai-01/rules-messages-v1.md)), and the family relay
online. Everything else is frozen and no outside family joins. An incomplete date is proposed and says what Regìa
chose. Cloud AI, if a model passes the measure, reads one text at a time after the person agrees, with processing in
the EU, and only after the privacy review. A family can be deleted from the relay by who manages it, and is deleted
after 12 months without access.

### Family on Android (2026-12-24, emulator, Android 14)

Release APK 0.10.1 and 0.10.2 against the real relay container, with a second member made of the same core. Worked: create,
invite, compare the code, approve, share the list both ways, assign a reminder, delete the family. Found and fixed in
0.10.2: without the exact-alarm permission Android may deliver a reminder minutes late, and any new plan in between (the
app opening, the hourly job, a family sync) cancelled it for good. Who only receives reminders was never asked for that
permission: the home page now says it. Also fixed: the notification request came before the welcome page, a refused
family form lost what was typed, a wrong key was called a removal, the code to compare was split over several lines.
Not covered: two real phones, a public server, places, battery savers, iOS.

## MVP-11 (2026-12-27): the family secretary

The owner ended the rule that nothing new is built before 14 days of real use: the app did not yet do enough to be worth
the trial, which now comes at the end. The goal is the main flow of report §6.2, whole, on Android: say, paste or
photograph something; it becomes an appointment, a reminder or something to buy; the family sees what concerns it; "cosa
ho giovedì?" answers with the notes themselves. One signed APK for each step:

1. Fixes to the family sync, alarms at the exact minute, closed experiments archived.
2. One SQLite store on the phone, one transaction for each change (ADR-002).
3. Appointments for oneself or the family, an hour's notice, an agenda.
4. Questions and search on the phone, answered by code with the notes found (ADR-011).
5. Text read from a photo on the phone, with an open engine and no telemetry, if it reads 16 of 20 invented sheets.
6. A model where the rules stop: it finds the words, code computes the date. Only if it beats the rules with no
   confident wrong time; in the cloud only in the EU, through a proxy apart from the relay, for the owner's own texts, with
   consent each time and at most 5 euro a month.
7. A second person who manages the family, deletion that deletes after 30 days, the relay online.

Step 3, appointments: a note such as "cena dai nonni sabato alle 20" or "dalle 16 alle 19" is proposed as an appointment and
one tap makes it a reminder. It is this person's alone unless the words name someone or everyone; a private one never leaves
the phone. It is announced an hour before, and the evening before too when it is before nine; every notice can be changed,
also on a reminder. The agenda shows a day or a week for everyone or for one person, and says what overlaps without
blocking it. Making a shared one private closes it for the others and keeps another note here.

Step 4, questions: "cosa ho giovedì?", "quando ho chiamato l'idraulico?", "cosa fa Mamma domani?" are read by rules on the
phone and answered with the notes, their time and whose they are. How the question was read is written above the answer.

Step 5, photos: Tesseract missed the threshold on photos as they are (10 of 20) and met it once the page is straightened and
its light evened out (20 of 20 on other sheets, all simulated). A photo taken, chosen or shared is read on the phone; its
title and the lines with a date go into the field, the whole text is one tap away.

Step 7, a family that lasts: a second adult can manage it, so that a lost phone does not end it. A discarded note waits 30
days in the bin; then its text is overwritten on every phone that had it. The relay deletes old operations once every
phone has read the state that replaces them, or after 60 days.

Then the trials HT-10, HT-11 and HT-13. No outside family before a review of the cryptography and of privacy. Not in this
increment: iOS, PDF, email, other calendars, push services, accounts, payments, actions outside Regìa.

## MVP-12 (2026-12-28): on the phone, for real

MVP-11 is merged and its APK has never run on a device. The goal is the same flow, reliable on real phones: say, paste or
photograph something; it becomes an appointment, a reminder or something to buy; the family sees what concerns it; a
question is answered with the notes. Owner decisions of the same day ([plan](superpowers/specs/2026-12-28-mvp12-design.md)):

1. The gate builds the release APK and runs the Dart client against the real core.
2. Trial on an emulator, upgrade included, then on the owner's phone (HT-10).
3. The core returns one complete proposal for a note; dates keep their time zone.
4. Family keys sealed with a key in the Android Keystore; a local error log without content; closed experiments archived.
5. Capture without opening the app first: widget, quick settings tile, on-device speech only.
6. The phone calendar, read only, never stored and never shared.
7. A daily encrypted backup in a folder the person chooses.
8. The relay hardened and online on an EU server; family sync stays at 15 minutes until a trial says otherwise.
9. A cloud model measured on `messages-v2`; built only if it passes, behind a separate proxy. It reads a text only after
   a privacy review, because the owner's messages are family logistics (MVP-9).

Then 14 days of use (HT-10, HT-11, HT-13) without new features.

## MVP-12 amendments and the path to the first slice (2026-12-29)

The promise to fulfil is the first slice of report §6.1, not the whole vision M1-M17.

Added to MVP-12:

- repetitions are computed by the core alone (today also by the app);
- who assigns a reminder due within an hour is warned that it may arrive late, and can send its words; no push service;
- the relay changes the membership in one transaction, keeps the database off the async threads and does its daily work
  apart from the requests;
- the APK signing key is copied to a safe place, and the owner registers for limited distribution before developer
  verification reaches Europe;
- a cloud model reads real texts only if the provider grants zero data retention in writing, after the privacy review.
  Otherwise it is measured on invented sentences and the app keeps the rules.

After MVP-12 and its 14 days of use, in this order:

1. **MVP-13, trust:** one deny-by-default policy function in Rust for every destination (Cedar stays deferred, ADR-005);
   for each thing its original words, source and history; export in clear; deletion verified.
2. **MVP-14, documents:** a shared PDF is read on the phone into a proposal; no connectors.
3. **MVP-15, one action with approval:** a confirmed appointment is written to the phone calendar, once, with its states
   in the store and no workflow runtime.
4. **MVP-16, iPhone.**

## Owner decision (2026-12-31): in the owner's hand

The app has never run on the owner's phone. Use starts now, for reminders, shopping, appointments and the family, and
the 14 days without new features start after step 4 below. This changes the order set on 2026-12-29.

- **Now:** rules read more shopping words and times; a signed APK on the owner's phone (HT-10).
- **Second phone:** an iPhone, so iOS comes into this increment with the essentials only: typing and dictation, paste,
  reminders, shopping, agenda, questions, family, a backup by hand, keys in the Keychain. Photo, "share to", shops,
  widget and calendar stay Android only and are said to be. The Apple paid program signs it.
- **Family on iPhone:** no push. The relay stays blind; the app says that news arrive when it is opened.
- **Relay:** on the owner's Arch box behind Tailscale Funnel, in place of the EU server of 2026-12-24. Moving later
  means making the family again, because the address is in the invite.

Steps: (1) in hand; (2) family ready: one proposal from the core, IANA zone, keys sealed, error log, relay hardened and
online; (3) iPhone; (4) automatic backup, widget and quick settings tile, calendar read; then 14 days (HT-10, HT-11,
HT-13). A cloud model stays a separate track, with the thresholds and conditions of 2026-12-29. After the 14 days:
trust (one policy, source and history, export, verified deletion), then writing a confirmed appointment to the calendar
with approval, then PDF.

## Out of the first vertical slice (not out of the vision)

Payments, open banking, agentic phone calls, public-administration automation, functional health assistance, advanced
ambient features, multiple specialist agents, A2A between agents, semantic search at scale, and all external
integrations not needed for the proof.
