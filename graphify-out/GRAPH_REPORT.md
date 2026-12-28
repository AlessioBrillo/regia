# Graph Report - regia  (2026-12-28)

## Corpus Check
- 270 files · ~196,117 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 69 file(s) not represented in the graph (top: (none) 15, .xml 14, .jsonl 13)

## Summary
- 3362 nodes · 7500 edges · 141 communities (119 shown, 22 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 439 edges (avg confidence: 0.85)
- Token cost: 414,020 input · 0 output

## Graph Freshness
- Built from commit: `44d0c247`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- AppError
- relay/src/lib.rs
- dat01/src/lib.rs
- Mobile FFI Dart Bindings
- alt_a.rs
- message.rs
- home.dart
- AuditEvent
- Provenance and Sources
- measure.py
- R0 Deterministic Rules
- domain/src/lib.rs
- DAT-01 Membership and Migration
- DAT-01 Sync Scenarios
- Collaborator handbook
- messages2.rs
- backup.dart
- Gen
- Experiment Cards
- App
- processes.rs
- agenda.dart
- AI-01 Router
- assist/src/ask.rs
- format.dart
- Assist Task Contract
- background.dart
- act.rs
- backup_test.dart
- cry01/src/lib.rs
- vox01/examples/run.rs
- llm.rs
- Circle
- Technical Report Vision
- Scorecard Workflow
- AI-01 Routing Tests
- tests/ask.rs
- Flutter Pubspec
- habit.rs
- tests/store.rs
- app/src/ask.rs
- cry01/tests/cases.rs
- Op
- Mobile Reminders Notifications
- status
- iOS Runner
- Task
- list.rs
- app.dart
- HT-13 — La famiglia usa Regìa per 14 giorni
- golden.rs
- CRY-01 results — reduced run for MVP-3 (2026-12-14)
- parts.rs
- Device
- r3.rs
- ObjectHeader
- src/family.rs
- r4.rs
- appointment.rs
- duration
- Risk register
- Tok
- flow_test.dart
- ShareError
- HT-12 — Mettere in funzione il relay della famiglia
- sheet.rs
- share_test.dart
- app/src/lib.rs
- Object
- share/src/wire.rs
- places.dart
- invite.rs
- Confidentiality
- ai01/examples/run.rs
- AI-01 AI gateway, task router and runtime evaluation
- Risk register
- tests/backup.rs
- Request
- voice_dates.rs
- What
- RepeatUnit
- Dependabot Config
- Human Task Issue Template
- PR Title Workflow
- AI-01 Adapter Contract
- Woodpecker CI Pipeline
- Timestamp
- AI-01 AI gateway, task router and runtime evaluation
- bench-phone.sh
- bench.rs
- fetch-ocr.sh
- Experiment Issue Template
- Feature Request Template
- Expect
- run.sh
- tests/family.rs
- ADR Proposal Template
- dat01/src/wire.rs
- src/messages.rs
- alt_b.rs
- Dependency Review Workflow
- regia-spike-cry01
- DAT-01 Increment 4 Tests
- POL-01 Results
- in-docker.sh
- Markdownlint Config
- recovery.rs
- DateRole
- Crate Manifests
- due.rs
- family.dart
- contact_links
- rust/src/lib.rs
- deserialize
- run
- normalise.rs
- adapters.rs
- Photo.kt
- build-apk.sh
- build-rust-android.sh
- make-keystore.sh
- places_test.dart
- regia-spike-vox01
- legacy.rs
- call
- deploy.sh
- body
- SourceKind
- setup.sh
- plan.dart
- Product hypothesis
- AI-01: the message set `messages-v1`

## God Nodes (most connected - your core abstractions)
1. `AppError` - 160 edges
2. `Circle` - 84 edges
3. `Tx` - 61 edges
4. `App` - 56 edges
5. `Device` - 56 edges
6. `Task` - 55 edges
7. `Request` - 50 edges
8. `Timestamp` - 50 edges
9. `ShareError` - 43 edges
10. `AltB` - 41 edges

## Surprising Connections (you probably didn't know these)
- `golden_scripts_match_the_frozen_rules()` --calls--> `count()`  [INFERRED]
  spikes/vox01/tests/scoring.rs → backend/relay/src/lib.rs
- `score()` --calls--> `fail()`  [INFERRED]
  spikes/ai01/src/score.rs → apps/mobile/rust/src/lib.rs
- `backup()` --calls--> `kind()`  [INFERRED]
  apps/mobile/rust/src/lib.rs → core/app/tests/backup.rs
- `daily()` --calls--> `named()`  [INFERRED]
  backend/relay/src/lib.rs → core/assist/src/parts.rs
- `tell()` --calls--> `due()`  [INFERRED]
  core/app/src/family.rs → spikes/ai01/src/messages2.rs

## Import Cycles
- 1-file cycle: `core/assist/src/normalise.rs -> core/assist/src/normalise.rs`
- 1-file cycle: `spikes/ai01/tests/common/mod.rs -> spikes/ai01/tests/common/mod.rs`
- 2-file cycle: `core/app/src/family.rs -> core/app/src/lib.rs -> core/app/src/family.rs`
- 2-file cycle: `core/app/src/lib.rs -> core/app/src/store.rs -> core/app/src/lib.rs`
- 2-file cycle: `core/assist/src/due.rs -> core/assist/src/message.rs -> core/assist/src/due.rs`
- 2-file cycle: `core/share/src/client.rs -> core/share/src/lib.rs -> core/share/src/client.rs`
- 2-file cycle: `core/share/src/invite.rs -> core/share/src/lib.rs -> core/share/src/invite.rs`
- 2-file cycle: `core/app/src/ask.rs -> core/app/src/lib.rs -> core/app/src/ask.rs`
- 2-file cycle: `core/app/src/backup.rs -> core/app/src/lib.rs -> core/app/src/backup.rs`
- 2-file cycle: `core/domain/src/audit.rs -> core/domain/src/lib.rs -> core/domain/src/audit.rs`
- 2-file cycle: `core/domain/src/envelope.rs -> core/domain/src/lib.rs -> core/domain/src/envelope.rs`
- 2-file cycle: `core/share/src/keys.rs -> core/share/src/lib.rs -> core/share/src/keys.rs`
- 2-file cycle: `core/share/src/lib.rs -> core/share/src/wire.rs -> core/share/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/visibility.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/label.rs -> core/domain/src/lib.rs -> core/domain/src/label.rs`
- 2-file cycle: `core/domain/src/id.rs -> core/domain/src/lib.rs -> core/domain/src/id.rs`
- 3-file cycle: `core/domain/src/entity.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs -> core/domain/src/entity.rs`
- 3-file cycle: `core/domain/src/envelope.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs -> core/domain/src/envelope.rs`

## Hyperedges (group relationships)
- **Binding principles of governed AI** — readme_agent_is_not_an_authority, readme_provenance_first_class, readme_deny_by_default_policy [EXTRACTED 1.00]
- **DAT-01 data model and sync alternatives** — docs_experiments_dat_01_data_model_sync_alternative_a, docs_experiments_dat_01_data_model_sync_alternative_b, docs_experiments_dat_01_data_model_sync_alternative_c [EXTRACTED 1.00]
- **G1 foundation experiments** — docs_roadmap_dat_01, docs_roadmap_pol_01, docs_roadmap_adr_012_flutter_trial, docs_roadmap_gate_g1 [EXTRACTED 1.00]
- **MVP-2 tester trial and its risks** — docs_handbook_tasks_ht_11_tester_trial_ht_11, docs_risk_register_r_20, docs_risk_register_r_21, docs_risk_register_r_22 [EXTRACTED 1.00]
- **ADRs pending until reproducible evidence (report 14.2)** — docs_adr_001_rust_core_perimeter_adr_001, docs_adr_002_data_model_source_of_truth_adr_002, docs_adr_003_sync_engine_conflict_semantics_adr_003, docs_adr_004_key_lifecycle_e2ee_mls_adr_004, docs_adr_006_backend_modular_monolith_adr_006, docs_adr_007_workflow_runtime_adr_007, docs_adr_008_ai_gateway_task_router_adr_008, docs_adr_009_ai_providers_runtimes_adr_009, docs_adr_010_telemetry_and_audit_adr_010 [EXTRACTED 1.00]
- **POL-01 differential comparison** — docs_experiments_pol_01_results_2026_11_12_oracle, docs_experiments_pol_01_results_2026_11_12_cedar, docs_experiments_pol_01_results_2026_11_12_rego_regorus [EXTRACTED 1.00]
- **Fail-closed access and data treatment** — docs_experiments_pol_01_policy_engine_deny_by_default, docs_adr_011_search_and_indexes_filter_before_results, docs_experiments_ai_01_ai_gateway_runtimes_routing_never_silent [INFERRED 0.75]
- **Evidence discipline for trials** — docs_handbook_handoff_raw_evidence, docs_handbook_handoff_no_threshold_change, docs_handbook_readme_trial_does_not_ratify, docs_experiments_vox_01_rules_increment_1_frozen_rules [INFERRED 0.85]
- **Rules and weights frozen before results** — docs_experiments_template_scoring_weights, docs_experiments_ai_01_rules_increment_1_frozen_rules, docs_experiments_dat_01_data_model_sync_conflict_rules, docs_experiments_ai_01_prompt_v1_prompt_p1 [INFERRED 0.85]
- **Governed agent action chain** — docs_vision_technical_report_v1_0_it_deterministic_policy, docs_vision_technical_report_v1_0_it_plan_policy_approval_execute, docs_vision_technical_report_v1_0_it_idempotency_outcome_unknown, docs_threat_model_readme_agent_controls [INFERRED 0.85]

## Communities (141 total, 22 thin omitted)

### Community 0 - "AppError"
Cohesion: 0.07
Nodes (18): check(), AppError, Backup, Capture, Corrupt, Due, Family, NotFound (+10 more)

### Community 1 - "relay/src/lib.rs"
Cohesion: 0.08
Nodes (59): activate(), admin(), After, app(), At, bearer(), bump(), Caller (+51 more)

### Community 2 - "dat01/src/lib.rs"
Cohesion: 0.06
Nodes (17): CANARY, CLIENTS, SHARED, CIRCLE_OBJ, DELETED, Error, MAX_SKEW_MS, MOVED (+9 more)

### Community 3 - "Mobile FFI Dart Bindings"
Cohesion: 0.01
Nodes (135): acceptSuggestion, addItems, admin, after, Answer, Appointment, approveMember, ask (+127 more)

### Community 4 - "alt_a.rs"
Cohesion: 0.10
Nodes (9): ASync, AltC, CSync, frame_roundtrip_all_shapes(), Halves, on_a(), pack(), unpack() (+1 more)

### Community 5 - "message.rs"
Cohesion: 0.15
Nodes (27): left_out(), a_paper_is_due_when_it_says_and_not_when_it_was_issued(), a_range_is_its_start_and_two_times_are_asked(), a_weekday_and_its_date_are_one_day(), an_order_to_the_assistant_and_a_bracket_say_nothing(), asked_day(), at_minute(), Chosen (+19 more)

### Community 6 - "home.dart"
Cohesion: 0.03
Nodes (67): _accept, _actions, _addItems, _askExact, _backupDue, backupFiles, _bought, build (+59 more)

### Community 7 - "AuditEvent"
Cohesion: 0.09
Nodes (23): allow_without_approver_is_unrepresentable(), AuditDecision, Allow, Deny, AuditEvent, AuditEventWire, AuditRecord, AuditResult (+15 more)

### Community 8 - "Provenance and Sources"
Cohesion: 0.09
Nodes (18): BlankReason, Confidence, ConfidenceOutOfRange, fact_json_roundtrip(), Locator, CharSpan, Page, TimeSpan (+10 more)

### Community 9 - "measure.py"
Cohesion: 0.09
Nodes (14): Limits, OCR-01: can the phone read a sheet somebody photographed?, Result, 2026-12-27, Set and score, OCR-01, version 2: the photo is corrected before it is read, Result, 2026-12-27, correct(), draw() (+6 more)

### Community 10 - "R0 Deterministic Rules"
Cohesion: 0.16
Nodes (26): amount(), clause(), clean_title(), clock(), dated(), digits(), document(), EVENT_CUES (+18 more)

### Community 11 - "domain/src/lib.rs"
Cohesion: 0.10
Nodes (25): Appointment, Area, Circle, DatedValue, Document, Event, Membership, Role (+17 more)

### Community 12 - "DAT-01 Membership and Migration"
Cohesion: 0.09
Nodes (38): Reason, Dependent, MovedAway, Revoked, Sim, create(), dependent_setup(), for_both! (+30 more)

### Community 13 - "DAT-01 Sync Scenarios"
Cohesion: 0.07
Nodes (35): run(), Dataset, Item, small_dataset_loads_and_has_canaries_and_partial_membership(), Act, act(), Create, Delete (+27 more)

### Community 14 - "Collaborator handbook"
Cohesion: 0.09
Nodes (27): Vosk small STT, VOX-01 increment 1 results, whisper.cpp base and small STT, VOX-01 gate: network, stability, canary, speed, Synthetic Piper TTS test set (clean and noisy), VOX-01 increment 1 frozen rules, WER and RTF scoring normalisation, W-01..W-06 workflow cases (+19 more)

### Community 15 - "messages2.rs"
Cohesion: 0.11
Nodes (20): answer(), Case, cases(), Copied, due(), NAMES, Part, part() (+12 more)

### Community 16 - "backup.dart"
Cohesion: 0.06
Nodes (30): _askCode, backupDue, backupMaxAgeDays, BackupPage, _BackupPageState, build, _busy, _code (+22 more)

### Community 17 - "Gen"
Cohesion: 0.23
Nodes (11): CircleInfo, document(), event(), Gen, generate(), memberships(), people(), persons() (+3 more)

### Community 18 - "Experiment Cards"
Cohesion: 0.11
Nodes (30): ADR-002 Data model and source of truth (proposed), Benchmark DAT-01 (data model and sync), S-08 byte criterion (reported metric, not a gate), ADR-003 Sync engine and conflict semantics (proposed), Flutter + Rust core trial (apps/mobile), regia_call JSON-in JSON-out FFI (regia-mobile), CL-01 Client comparison, Device matrix (Windows, Android, iPhone+Mac, Arch) (+22 more)

### Community 19 - "App"
Cohesion: 0.12
Nodes (12): App, member_name(), NewPlan, Origin, Sending, State, state(), stored() (+4 more)

### Community 20 - "processes.rs"
Cohesion: 0.19
Nodes (12): delays(), kill_after(), reopen(), resync(), s07_a_killed_process_leaves_a_whole_store(), s07_b_killed_process_leaves_a_whole_store(), s07_kill(), s12_a_two_processes_lose_nothing() (+4 more)

### Community 21 - "agenda.dart"
Cohesion: 0.07
Nodes (28): AgendaTab, _AgendaTabState, all, at, build, createState, currentOf, _day (+20 more)

### Community 22 - "AI-01 Router"
Cohesion: 0.12
Nodes (18): TaskResult, Validation, Failed, Valid, AuditRecord, Candidate, Gateway, Meta (+10 more)

### Community 23 - "assist/src/ask.rs"
Cohesion: 0.20
Nodes (14): after_month(), ASKING, is_past(), midnight(), month_start(), period(), Question, read() (+6 more)

### Community 24 - "format.dart"
Cohesion: 0.11
Nodes (18): after, agenda, at, day, _days, describe, evening, groups (+10 more)

### Community 25 - "Assist Task Contract"
Cohesion: 0.13
Nodes (21): CONTRACT_VERSION, Dated, Obj, ObjKind, Document, Event, Note, Task (+13 more)

### Community 26 - "background.dart"
Cohesion: 0.06
Nodes (31): backgroundSync, body, callbackDispatcher, dir, family, id, init, initialize (+23 more)

### Community 27 - "act.rs"
Cohesion: 0.17
Nodes (12): Op, Accept, Add, Bought, Cancel, Complete, Confirm, Edit (+4 more)

### Community 28 - "backup_test.dart"
Cohesion: 0.07
Nodes (25): backup, call, calls, changed, _code, confirmed, dir, _error (+17 more)

### Community 29 - "cry01/src/lib.rs"
Cohesion: 0.13
Nodes (9): Device, join_ok(), join_tag(), key_bytes(), Public, Relay, Signed, verification_code() (+1 more)

### Community 30 - "vox01/examples/run.rs"
Cohesion: 0.06
Nodes (40): arg(), CPUS, docker(), main(), mem_mib(), MEMORY, pct(), Run (+32 more)

### Community 31 - "llm.rs"
Cohesion: 0.14
Nodes (12): extract_system_prompt(), messages(), parse(), PROMPT_DOC, PROMPT_VERSION, system_prompt(), TOKENS_IN, TOKENS_OUT (+4 more)

### Community 32 - "Circle"
Cohesion: 0.09
Nodes (16): actor(), AltA, changed_objs(), cuts_of(), decode(), derive(), derive_vis(), device_of() (+8 more)

### Community 33 - "Technical Report Vision"
Cohesion: 0.08
Nodes (31): Experimental release checklist, Non-negotiable gates before multi-person real data (§8.2), AR-02 Real local-first, AR-07 Governed agent, AR-09 Replaceable AI providers, R-01 CRDT + SQL + E2EE complexity unsustainable, DAT-01 storage and sync experiment, AI gateway with local/cloud task router (+23 more)

### Community 34 - "Scorecard Workflow"
Cohesion: 0.08
Nodes (23): permissions, runs-on, steps, jobs, analysis, name, on, branch_protection_rule (+15 more)

### Community 35 - "AI-01 Routing Tests"
Cohesion: 0.18
Nodes (14): Fake, nothing(), req(), cloud(), cloud_runs_only_with_consent(), local_failing(), r01_secret_with_only_cloud_stops(), r02_restricted_never_falls_back_to_cloud() (+6 more)

### Community 36 - "tests/ask.rs"
Cohesion: 0.16
Nodes (11): a_corrected_note_is_found_by_the_old_words_too_and_a_discarded_one_is_not(), at(), Case, nov(), store(), the_questions_are_answered_with_the_right_notes(), ASK-01: the question set `ask-v1`, Limits (+3 more)

### Community 37 - "Flutter Pubspec"
Cohesion: 0.08
Nodes (25): dependencies, ffi, file_picker, flutter, flutter_local_notifications, flutter_localizations, geolocator, native_geofence (+17 more)

### Community 38 - "habit.rs"
Cohesion: 0.31
Nodes (12): a_regular_habit_is_proposed_one_interval_after_the_last_trip(), a_skip_moves_the_next_proposal_and_an_older_skip_does_not(), day(), Habit, MIN_TRIPS, next_due(), on(), RULES (+4 more)

### Community 39 - "tests/store.rs"
Cohesion: 0.18
Nodes (11): a_killed_process_loses_nothing_it_had_said_was_saved(), a_store_without_the_index_of_words_gets_it(), an_interrupted_move_starts_again_or_is_finished(), an_unreadable_line_stops_the_move_and_every_file_stays(), check_moved(), child_that_writes_until_killed(), FILES, now() (+3 more)

### Community 40 - "app/src/ask.rs"
Cohesion: 0.25
Nodes (9): Answer, answer(), App, Found, MOST, nth(), turn(), wall() (+1 more)

### Community 41 - "cry01/tests/cases.rs"
Cohesion: 0.25
Nodes (9): family(), k01_k02_every_member_reads_and_a_stranger_does_not(), k02_an_unknown_author_or_a_forged_body_is_refused(), k03_k07_a_new_device_reads_later_data_and_needs_a_snapshot_for_earlier_data(), k04_k08_k11_a_removed_member_gets_nothing_new_and_is_refused_but_keeps_copies(), k09_k10_a_key_backup_reads_old_copies_only_and_a_lost_device_rejoins_from_a_snapshot(), metrics_at_two_and_five_members(), RUNS (+1 more)

### Community 42 - "Op"
Cohesion: 0.18
Nodes (12): File, create(), main(), now_ms(), write_a(), Op, Create, Delete (+4 more)

### Community 43 - "Mobile Reminders Notifications"
Cohesion: 0.05
Nodes (33): _aheadDetails, _android, _askedExact, askExact, askNotifications, at, bodyFor, _details (+25 more)

### Community 44 - "status"
Cohesion: 0.34
Nodes (13): status(), a_change_from_a_newer_app_waits_for_the_update_instead_of_being_lost(), a_flood_stops_only_who_makes_it(), a_lost_answer_to_a_removal_does_not_block_the_family(), a_member_cannot_overwrite_what_was_never_shared_nor_sign_for_others(), a_member_list_by_who_does_not_manage_the_family_is_refused(), device(), raw_relay() (+5 more)

### Community 45 - "iOS Runner"
Cohesion: 0.11
Nodes (6): AppDelegate, SceneDelegate, RunnerTests, Flutter, UIKit, XCTest

### Community 46 - "Task"
Cohesion: 0.13
Nodes (31): chosen(), moved(), a_capture_is_a_proposed_task_that_cites_a_source_that_exists(), a_chosen_area_states_its_reason(), a_confirmed_due_date_cites_the_note(), AreaError, BlankReason, AT (+23 more)

### Community 47 - "list.rs"
Cohesion: 0.19
Nodes (18): a_dictated_list_is_split_on_commas_and_conjunctions(), bare(), CUES, DATE_WORDS, date_words_are_left_out_of_items(), duplicates_are_dropped_by_key(), Items, items() (+10 more)

### Community 48 - "app.dart"
Cohesion: 0.06
Nodes (24): backupFiles, build, createState, _onboarding, onOnboarded, places, regia, RegiaApp (+16 more)

### Community 49 - "HT-13 — La famiglia usa Regìa per 14 giorni"
Cohesion: 0.07
Nodes (25): iOS launch screen assets, regia_call C ABI (regia-mobile crate), Regia mobile app (MVP-1 and MVP-2), Release APK signing key kept outside repository, Shopping lists and purchase-habit proposals, Shopping re-add proposal after three purchases, Install Regia on Android (tester guide), Local-only data, no account, no backup (+17 more)

### Community 50 - "golden.rs"
Cohesion: 0.42
Nodes (8): golden(), c01_r0_always_returns_a_valid_result(), c02_c03_bad_output_is_rejected(), c04_swapped_adapter_same_contract(), gateway(), golden_file_is_sound(), r0_has_no_dangerous_error_and_reports_its_pass_rate(), scorer_detects_each_dangerous_error()

### Community 51 - "CRY-01 results — reduced run for MVP-3 (2026-12-14)"
Cohesion: 0.29
Nodes (7): Cases, CRY-01 results — reduced run for MVP-3 (2026-12-14), Effect, Gate, Library facts, Metrics, Setup

### Community 52 - "parts.rs"
Cohesion: 0.14
Nodes (25): a_greeting_is_no_part_and_a_time_follows_its_day(), a_list_runs_on_until_a_date_or_a_new_cue(), a_name_must_be_a_whole_word_and_alone(), a_recurring_note_is_not_swallowed_by_a_list(), a_short_date_stays_with_its_note_in_either_order(), a_verb_ends_a_list_and_a_thing_to_buy_does_not(), blank_or_plain_text_is_at_most_one_part(), GREETINGS (+17 more)

### Community 54 - "r3.rs"
Cohesion: 0.12
Nodes (13): first(), Judge, local(), main(), Row, Score, second(), agent() (+5 more)

### Community 55 - "ObjectHeader"
Cohesion: 0.26
Nodes (10): Person, every_field_is_required(), header(), json_roundtrip(), ObjectHeader, unknown_fields_are_rejected(), Fact, Provenance (+2 more)

### Community 56 - "src/family.rs"
Cohesion: 0.08
Nodes (31): Added, change_of(), CHUNK, Closed, events_of(), FamilyMember, FamilyStatus, Joiner (+23 more)

### Community 57 - "r4.rs"
Cohesion: 0.14
Nodes (7): add_tokens(), Reader, Cloud, Local, Rules, content(), Mistral

### Community 58 - "appointment.rs"
Cohesion: 0.23
Nodes (8): a_range_says_when_it_ends(), EVERYONE, GOING, HAPPENS, propose(), Read, read(), TO_DO

### Community 59 - "duration"
Cohesion: 0.13
Nodes (8): main(), spread(), KEY, now(), files(), invalid_fixtures_are_refused_for_the_stated_reason(), REFUSED, valid_fixtures_roundtrip_exactly()

### Community 60 - "Risk register"
Cohesion: 0.05
Nodes (53): AR-01 Explicit domains and contracts, AR-03 Deterministic convergence, AR-04 Circle boundaries enforced everywhere, AR-05 Encryption consistent with threat model, AR-06 Knowledge provenance, AR-08 Resumable workflows, AR-10 Explicit degradation, AR-11 Data portability (+45 more)

### Community 61 - "Tok"
Cohesion: 0.40
Nodes (13): before(), days(), minutes(), next_period(), Scan, scan(), time_at(), TimeAt (+5 more)

### Community 62 - "flow_test.dart"
Cohesion: 0.05
Nodes (36): main, ten, visit, call, Core, family, item, last (+28 more)

### Community 63 - "ShareError"
Cohesion: 0.10
Nodes (17): Active, Epoch, Pending, Pulled, read(), Relay, Sealed, Seq (+9 more)

### Community 64 - "HT-12 — Mettere in funzione il relay della famiglia"
Cohesion: 0.18
Nodes (10): Comandi, Criteri di accettazione, Dove finisce il risultato, Evidenze da conservare, HT-12 — Mettere in funzione il relay della famiglia, Input e prerequisiti, Obiettivo, Perché serve una persona (+2 more)

### Community 65 - "sheet.rs"
Cohesion: 0.28
Nodes (5): DATED, gist(), read(), when, event

### Community 66 - "share_test.dart"
Cohesion: 0.12
Nodes (10): blank, bridge, FakeShare, field, incoming, main, now, picture (+2 more)

### Community 67 - "app/src/lib.rs"
Cohesion: 0.06
Nodes (52): a_change_that_fails_half_way_changes_nothing(), a_corrected_note_keeps_its_date_and_source(), a_day_without_time_is_proposed_but_not_stored_as_a_due_date(), a_dictated_list_is_filed_after_confirmation_and_keeps_the_notes_source(), a_dictated_note_becomes_a_reminder_only_after_confirmation_and_survives_a_restart(), a_done_note_is_listed_and_can_be_opened_again(), a_habit_is_proposed_when_due_accepted_with_its_evidence_and_survives_a_restart(), a_lost_identity_is_not_silently_replaced() (+44 more)

### Community 68 - "Object"
Cohesion: 0.11
Nodes (20): Envelope, non_blank(), Object, Area, Circle, Document, Event, Membership (+12 more)

### Community 69 - "share/src/wire.rs"
Cohesion: 0.12
Nodes (16): DeviceKeys, a_member_reads_and_verifies_and_everyone_else_is_refused(), Body, Changes, Roster, Snapshot, invite_and_join_request_detect_tampering(), MAX_PLAIN (+8 more)

### Community 70 - "places.dart"
Cohesion: 0.10
Nodes (18): _add, _askName, build, _busy, createState, fences, init, initState (+10 more)

### Community 71 - "invite.rs"
Cohesion: 0.15
Nodes (4): Invite, JoinRequest, PREFIX, random_bytes()

### Community 72 - "Confidentiality"
Cohesion: 0.15
Nodes (8): ALL, Confidentiality, Circle, Public, Restricted, Secret, UnknownLabel, title()

### Community 73 - "ai01/examples/run.rs"
Cohesion: 0.17
Nodes (17): arg(), detail(), main(), pct(), tag(), Golden, dangerous(), date_keys() (+9 more)

### Community 74 - "AI-01 AI gateway, task router and runtime evaluation"
Cohesion: 0.42
Nodes (7): AI-01 AI gateway, task router and runtime evaluation, R0 deterministic rules baseline, TaskRequest / TaskResult versioned contract, Frozen intent extraction prompt p1, R0 baseline results: 117/124, 0 dangerous, AI-01 increment 1 frozen rules, Golden set intent-v1 (124 cases, 58 critical)

### Community 75 - "Risk register"
Cohesion: 0.12
Nodes (25): allowBackup off, no sync in MVP-1, apps/mobile/scripts/build-apk.sh Android APK build, CL-01 reduced run (ADR-012 trial evidence), HT-10 Regìa on the phone for 14 days, Confirmed reminder is a fixed instant in phone timezone, Anonymous tester questionnaire (numbers only), Purchase habit proposal (needs at least three purchases), HT-11 Regìa tried by other people for 14 days (+17 more)

### Community 76 - "tests/backup.rs"
Cohesion: 0.18
Nodes (17): BackupError, NotConfirmed, NotEmpty, NotSetUp, Unreadable, WrongCode, a_backup_made_before_the_database_still_restores(), a_backup_restores_on_a_fresh_phone_and_the_same_code_keeps_working() (+9 more)

### Community 77 - "Request"
Cohesion: 0.04
Nodes (47): Request, AcceptSuggestion, AddItems, ApproveMember, Ask, Assign, BackupConfirm, BackupSaved (+39 more)

### Community 78 - "voice_dates.rs"
Cohesion: 0.43
Nodes (3): now(), reminder_scripts_get_the_expected_instant(), scripts()

### Community 79 - "What"
Cohesion: 0.25
Nodes (8): What, Appointments, Bought, Done, Late, Open, ToBuy, Undated

### Community 80 - "RepeatUnit"
Cohesion: 0.33
Nodes (6): Repeat, RepeatUnit, Day, Month, Week, Year

### Community 81 - "Dependabot Config"
Cohesion: 0.14
Nodes (13): update-types, update-types, prefix, actions-minor-patch, cargo-minor-patch, interval, updates, commit-message (+5 more)

### Community 82 - "Human Task Issue Template"
Cohesion: 0.14
Nodes (13): description, label, options, placeholder, body, attributes, id, type (+5 more)

### Community 83 - "PR Title Workflow"
Cohesion: 0.14
Nodes (13): GITHUB_TOKEN, jobs, title, name, on, pull_request, permissions, pull-requests (+5 more)

### Community 85 - "Woodpecker CI Pipeline"
Cohesion: 0.17
Nodes (11): CARGO_BUILD_JOBS, CARGO_HOME, CARGO_TERM_COLOR, RUSTDOCFLAGS, steps, commands, environment, image (+3 more)

### Community 86 - "Timestamp"
Cohesion: 0.14
Nodes (19): BASE_MS, BASE_SECS, canary_marks_exactly_restricted_and_secret_and_they_are_never_server_readable(), cardinalities_match_the_declared_profile(), collect_sources(), covers_every_label_visibility_kind_and_date_role(), DAY, depth() (+11 more)

### Community 87 - "AI-01 AI gateway, task router and runtime evaluation"
Cohesion: 0.07
Nodes (40): AGENTS.md agent instructions, CI gate (.woodpecker/ci.yml, ci-local), CLAUDE.md (includes AGENTS.md), Code of Conduct (Contributor Covenant 2.1), Contributing guide, Definition of Done (report 9.2), Signed and signed-off commits (DCO), ADR template (+32 more)

### Community 89 - "bench.rs"
Cohesion: 0.09
Nodes (11): main(), main(), MAX_RATIO, P95_MS, report(), loc(), main(), pct() (+3 more)

### Community 91 - "Experiment Issue Template"
Cohesion: 0.17
Nodes (11): label, placeholder, body, attributes, id, type, validations, description (+3 more)

### Community 92 - "Feature Request Template"
Cohesion: 0.17
Nodes (11): description, label, body, attributes, id, type, validations, description (+3 more)

### Community 95 - "tests/family.rs"
Cohesion: 0.18
Nodes (31): join(), person(), relay(), serve(), serve_app(), a_change_whose_answer_was_lost_is_not_sent_twice_over_a_newer_one(), a_concurrent_change_is_resolved_by_relay_order_and_shown(), a_correction_and_an_undo_reach_the_others() (+23 more)

### Community 96 - "ADR Proposal Template"
Cohesion: 0.18
Nodes (10): label, body, attributes, id, type, validations, description, labels (+2 more)

### Community 97 - "dat01/src/wire.rs"
Cohesion: 0.35
Nodes (11): Msg, Have, BINARY_TAG, compact_encoding_is_smaller_than_json(), decode(), empty_message_is_refused(), encode(), have_roundtrips_without_json() (+3 more)

### Community 98 - "src/messages.rs"
Cohesion: 0.11
Nodes (14): answer(), Case, cases(), Part, passes(), PROMPT, PROMPT_DOC, PROMPT_VERSION (+6 more)

### Community 99 - "alt_b.rs"
Cohesion: 0.09
Nodes (29): Derived, AltB, Batch, BSync, covered(), Cuts, cuts_on(), db() (+21 more)

### Community 100 - "Dependency Review Workflow"
Cohesion: 0.20
Nodes (9): jobs, review, name, on, permissions, contents, runs-on, steps (+1 more)

### Community 102 - "DAT-01 Increment 4 Tests"
Cohesion: 0.25
Nodes (8): S-08 small backlog tests, DAT-01 increment 4 test run, Hybrid logical clock ordering and device tie-break, S-09/S-10 membership revocation and circle move tests (alt A, B, C), S-06 schema migration tests (alt A, B, C), S-07/S-12 killed and concurrent process tests, S-01..S-05, S-11 offline sync and conflict tests, Compact wire encoding with JSON oracle roundtrip

### Community 103 - "POL-01 Results"
Cohesion: 0.26
Nodes (8): Synthetic dataset with CANARY markers, POL-01 raw latency output, Cedar policy engine, POL-01 Policy engine spike (Cedar vs OPA/Rego), Cedar policy engine (cedar-policy 4.14.1), Hand-written policy oracle (differential fixture), POL-01 results, Rego via regorus 0.15.0

### Community 104 - "in-docker.sh"
Cohesion: 0.67
Nodes (5): in_container(), MSYS_NO_PATHCONV, runner(), in-docker.sh script, sync_inputs()

### Community 105 - "Markdownlint Config"
Cohesion: 0.20
Nodes (9): config, default, MD013, MD024, MD033, MD041, MD060, ignores (+1 more)

### Community 107 - "recovery.rs"
Cohesion: 0.19
Nodes (11): Secret, a_mistyped_code_is_invalid_not_refused(), another_code_or_a_damaged_file_opens_nothing(), generate(), identity(), MAX_PLAIN, open(), recipient_of() (+3 more)

### Community 109 - "DateRole"
Cohesion: 0.40
Nodes (5): DateRole, Appointment, Due, Issued, Payment

### Community 110 - "Crate Manifests"
Cohesion: 0.43
Nodes (8): regia-app, regia-assist, regia-domain, regia-mobile, regia-relay, regia-share, regia-spike-ai01, regia-spike-dat01

### Community 112 - "due.rs"
Cohesion: 0.15
Nodes (22): a_recurring_phrase_asks_instead_of_becoming_one_date(), a_repetition_a_step_cannot_say_is_asked_not_guessed(), a_repetition_is_read_with_its_step_and_first_time(), an_evening_hour_is_not_read_as_the_morning(), bare(), Due, Ask, At (+14 more)

### Community 113 - "family.dart"
Cohesion: 0.08
Nodes (23): _approve, _ask, build, _busy, _check, _create, createState, _delete (+15 more)

### Community 115 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 116 - "rust/src/lib.rs"
Cohesion: 0.14
Nodes (20): answer(), APP, at(), captured(), done(), fail(), Failure, family() (+12 more)

### Community 117 - "deserialize"
Cohesion: 0.10
Nodes (9): IdError, Malformed, WrongVersion, typed_id!, ServerVisibility, EndToEndEncrypted, ServerReadable, TransientWorker (+1 more)

### Community 118 - "run"
Cohesion: 0.27
Nodes (8): clarify(), clauses(), extract(), R0, .ID, .VERSION, run(), strip_brackets()

### Community 119 - "normalise.rs"
Cohesion: 0.24
Nodes (13): core(), EN_UNITS, everything_else_keeps_its_bytes(), IT_UNITS, normalise(), number(), pm_after(), spans() (+5 more)

### Community 120 - "adapters.rs"
Cohesion: 0.18
Nodes (4): c02_truncated_output_creates_nothing(), c03_evidence_not_in_input_is_rejected(), OBJECTS, user_message_follows_the_frozen_template()

### Community 128 - "places_test.dart"
Cohesion: 0.11
Nodes (14): PlaceError, RegiaError, addPlace, enterText, FakePhone, main, names, pump (+6 more)

### Community 135 - "legacy.rs"
Cohesion: 0.08
Nodes (25): App, BackupStatus, Bundle, FORMAT, FORMAT_1, jsonl(), Setup, ASIDE (+17 more)

### Community 138 - "call"
Cohesion: 0.29
Nodes (10): a_slow_relay_holds_nobody_else(), backup(), call(), error_json(), handle(), regia_call(), regia_free(), repeating() (+2 more)

### Community 140 - "body"
Cohesion: 0.15
Nodes (12): description, label, value, body, attributes, id, type, validations (+4 more)

### Community 143 - "SourceKind"
Cohesion: 0.33
Nodes (6): SourceKind, Email, Image, Pdf, Text, Voice

### Community 146 - "setup.sh"
Cohesion: 0.53
Nodes (5): check(), fetch(), MSYS_NO_PATHCONV, setup.sh script, tree_sha()

### Community 149 - "plan.dart"
Cohesion: 0.04
Nodes (43): _answer, _ask, AskPage, _AskPageState, build, createState, dispose, _examples (+35 more)

### Community 153 - "Product hypothesis"
Cohesion: 0.25
Nodes (6): Before any external paying user, Price to test, Product hypothesis, What would confirm or refute it, Who and what, Cinque domande a 8-10 genitori

### Community 154 - "AI-01: the message set `messages-v1`"
Cohesion: 0.08
Nodes (20): AI-01: prompt `m1` for the message set, System prompt, AI-01: prompt `m2` for the message set `messages-v2`, System prompt, AI-01: a second real runtime through the gateway (2026-12-25), Limits, Result, Run (+12 more)

## Knowledge Gaps
- **781 isolated node(s):** `_usual`, `due`, `open`, `all`, `at` (+776 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1344 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Regìa roadmap` connect `Risk register` to `Technical Report Vision`, `Collaborator handbook`, `HT-13 — La famiglia usa Regìa per 14 giorni`, `Experiment Cards`, `AI-01 AI gateway, task router and runtime evaluation`, `Product hypothesis`, `Risk register`?**
  _High betweenness centrality (0.079) - this node is a cross-community bridge._
- **What connects `_usual`, `due`, `open` to the rest of the system?**
  _781 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `AppError` be split into smaller, more focused modules?**
  _Cohesion score 0.07163561076604555 - nodes in this community are weakly interconnected._
- **Why does `AppError` connect `AppError` to `app/src/lib.rs`, `legacy.rs`, `app/src/ask.rs`, `AuditEvent`, `tests/backup.rs`, `Task`, `App`, `rust/src/lib.rs`, `src/family.rs`, `ShareError`?**
  _High betweenness centrality (0.054) - this node is a cross-community bridge._
- **Should `relay/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0772520716385993 - nodes in this community are weakly interconnected._
- **Why does `HT-03 DAT-01 exploratory test` connect `Collaborator handbook` to `bench.rs`, `Experiment Cards`, `AI-01 AI gateway, task router and runtime evaluation`?**
  _High betweenness centrality (0.044) - this node is a cross-community bridge._
- **Should `dat01/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05858585858585859 - nodes in this community are weakly interconnected._