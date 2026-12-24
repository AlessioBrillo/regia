# Graph Report - regia  (2026-12-24)

## Corpus Check
- 277 files · ~194,796 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 67 file(s) not represented in the graph (top: (none) 15, .xml 13, .jsonl 9)

## Summary
- 3468 nodes · 8417 edges · 160 communities (142 shown, 18 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 444 edges (avg confidence: 0.85)
- Token cost: 414,020 input · 0 output

## Graph Freshness
- Built from commit: `5d80494d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Slice and Fingerprint Tests
- relay/src/lib.rs
- Act and Reminders Example
- Mobile FFI Dart Bindings
- alt_a.rs
- message.rs
- home.dart
- processes.rs
- Provenance and Sources
- Audit Events
- R0 Deterministic Rules
- envelope.rs
- DAT-01 Membership and Migration
- DAT-01 Sync Scenarios
- Collaborator Handbook and Tasks
- synthetic/verify.rs
- backup.dart
- Gen
- Experiment Cards
- AppError
- Workflow
- POL-01 Rego Oracle
- AI-01 Router
- App
- slice_check.rs
- Assist Task Contract
- background.dart
- alt_a.rs
- backup_test.dart
- cry01/src/lib.rs
- vox01/src/lib.rs
- llm.rs
- alt_b.rs
- Technical Report Vision
- Scorecard Workflow
- AI-01 Routing Tests
- Cedar Engine
- Flutter Pubspec
- habit.rs
- vox01/examples/run.rs
- POL-01 Case Tests
- cry01/tests/cases.rs
- Project Principles and Contributing
- Mobile Reminders Notifications
- Workflow Tests
- iOS Runner
- Timestamp
- Replica
- app.dart
- HT-11 Regìa tried by other people for 14 days
- golden.rs
- CRY-01 results — reduced run for MVP-3 (2026-12-14)
- parts.rs
- Circle
- r3.rs
- POL-01 Latency and Requests
- src/family.rs
- r4.rs
- inspect.rs
- review.rs
- Risk register
- Circle
- flow_test.dart
- ShareError
- POL-01 Oracle Tests
- Reminder Tests
- Domain Slice Tests
- app/src/lib.rs
- jsonl.rs
- share/src/wire.rs
- places.dart
- invite.rs
- Confidentiality
- list.rs
- WorkflowEvent
- Regìa roadmap
- tests/backup.rs
- Request
- Norm-1 Normalisation
- .load
- examples/backlog.rs
- Dependabot Config
- Human Task Issue Template
- PR Title Workflow
- AI-01 Adapter Contract
- Woodpecker CI Pipeline
- Timestamp
- AI-01 AI gateway, task router and runtime evaluation
- Task
- Op
- examples/capture.rs
- Experiment Issue Template
- Feature Request Template
- src/reminder.rs
- POL-01 Actions
- tests/family.rs
- ADR Proposal Template
- dat01/src/wire.rs
- Due
- background_test.dart
- Dependency Review Workflow
- regia-spike-cry01
- DAT-01 Increment 4 Tests
- POL-01 Results
- in-docker.sh
- Markdownlint Config
- idempotency.rs
- recovery.rs
- deserialize
- share_test.dart
- Crate Manifests
- extract.rs
- due.rs
- family.dart
- wfe01/tests/cases.rs
- contact_links
- score.rs
- id.rs
- Object
- fs
- query.rs
- MainActivity
- build-apk.sh
- build-rust-android.sh
- make-keystore.sh
- view.rs
- WorkflowEvent
- places_test.dart
- regia-spike-vox01
- src/backup.rs
- Value
- call
- deploy.sh
- main
- client.rs
- done.dart
- BackupError
- value
- normalize
- setup.sh
- messages.rs
- PolicyVersion
- format.dart
- share.dart
- path
- Product hypothesis
- AI-01: the message set `messages-v1`
- reminders.rs
- HT-12 — Mettere in funzione il relay della famiglia
- offsetdatetime
- examples/verify.rs
- examples/audit.rs

## God Nodes (most connected - your core abstractions)
1. `Timestamp` - 116 edges
2. `AppError` - 95 edges
3. `Circle` - 84 edges
4. `Task` - 57 edges
5. `Device` - 56 edges
6. `Workflow` - 51 edges
7. `App` - 46 edges
8. `AltB` - 46 edges
9. `Object` - 43 edges
10. `AuditEvent` - 43 edges

## Surprising Connections (you probably didn't know these)
- `golden_scripts_match_the_frozen_rules()` --calls--> `count()`  [INFERRED]
  spikes/vox01/tests/scoring.rs → backend/relay/src/lib.rs
- `ADR-009 AI providers and runtimes (proposed)` --references--> `regia-assist crate (norm-1, R0, due-date proposal)`  [INFERRED]
  docs/adr/009-ai-providers-runtimes.md → README.md
- `read()` --calls--> `ask()`  [INFERRED]
  core/assist/src/message.rs → spikes/ai01/examples/extract.rs
- `read()` --calls--> `split_parts()`  [INFERRED]
  spikes/ai01/tests/messages.rs → core/assist/src/parts.rs
- `run()` --references--> `Timestamp`  [INFERRED]
  spikes/ai01/examples/extract.rs → core/domain/src/entity.rs

## Import Cycles
- 1-file cycle: `core/assist/src/normalise.rs -> core/assist/src/normalise.rs`
- 1-file cycle: `spikes/ai01/tests/common/mod.rs -> spikes/ai01/tests/common/mod.rs`
- 2-file cycle: `core/assist/src/due.rs -> core/assist/src/message.rs -> core/assist/src/due.rs`
- 2-file cycle: `core/domain/src/fingerprint.rs -> core/domain/src/lib.rs -> core/domain/src/fingerprint.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/visibility.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/view.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/reminder.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/envelope.rs -> core/domain/src/lib.rs -> core/domain/src/envelope.rs`
- 2-file cycle: `core/app/src/family.rs -> core/app/src/lib.rs -> core/app/src/family.rs`
- 2-file cycle: `core/domain/src/id.rs -> core/domain/src/lib.rs -> core/domain/src/id.rs`
- 2-file cycle: `core/share/src/lib.rs -> core/share/src/wire.rs -> core/share/src/lib.rs`
- 2-file cycle: `core/share/src/client.rs -> core/share/src/lib.rs -> core/share/src/client.rs`
- 2-file cycle: `core/app/src/backup.rs -> core/app/src/lib.rs -> core/app/src/backup.rs`
- 2-file cycle: `core/domain/src/audit.rs -> core/domain/src/lib.rs -> core/domain/src/audit.rs`
- 2-file cycle: `core/share/src/invite.rs -> core/share/src/lib.rs -> core/share/src/invite.rs`
- 2-file cycle: `core/share/src/keys.rs -> core/share/src/lib.rs -> core/share/src/keys.rs`
- 2-file cycle: `core/domain/src/label.rs -> core/domain/src/lib.rs -> core/domain/src/label.rs`
- 3-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs`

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
- **Capture, review, approved action, audit and reminder slice** — docs_handbook_tasks_ht_06_slice_demo_cited_query, docs_handbook_tasks_ht_06_slice_demo_area_review, docs_handbook_tasks_ht_07_act_demo_governed_action_chain, docs_handbook_tasks_ht_07_act_demo_content_free_audit, docs_handbook_tasks_ht_07_act_demo_content_free_reminder, docs_handbook_tasks_ht_08_audit_reminders_read_only_views [INFERRED 0.85]

## Communities (160 total, 18 thin omitted)

### Community 0 - "Slice and Fingerprint Tests"
Cohesion: 0.13
Nodes (28): ActionDraft, propose_action_for_task(), CONTEXT_DOMAIN, context_fingerprint_is_deterministic_and_binding(), digest(), domains_are_separated(), FingerprintError, Blank (+20 more)

### Community 1 - "relay/src/lib.rs"
Cohesion: 0.07
Nodes (35): activate(), admin(), After, app(), bearer(), bump(), Caller, count() (+27 more)

### Community 2 - "Act and Reminders Example"
Cohesion: 0.10
Nodes (33): Args, ask_approval(), DEFAULT_POLICY_HASH, DEFAULT_PROPOSAL_HASH, DEMO_APPROVER, DEMO_PRINCIPAL, drive(), due_hint() (+25 more)

### Community 3 - "Mobile FFI Dart Bindings"
Cohesion: 0.02
Nodes (117): acceptSuggestion, addItems, admin, after, approveMember, assign, assigned, assignedTo (+109 more)

### Community 4 - "alt_a.rs"
Cohesion: 0.07
Nodes (21): actor(), changed_objs(), cuts_of(), decode(), derive(), derive_vis(), device_of(), encode() (+13 more)

### Community 5 - "message.rs"
Cohesion: 0.16
Nodes (34): a_paper_is_due_when_it_says_and_not_when_it_was_issued(), a_range_is_its_start_and_two_times_are_asked(), a_weekday_and_its_date_are_one_day(), an_order_to_the_assistant_and_a_bracket_say_nothing(), at_minute(), before(), day_at(), day_of() (+26 more)

### Community 6 - "home.dart"
Cohesion: 0.03
Nodes (56): _accept, _actions, _addItems, _askExact, _backupDue, backupFiles, _bought, build (+48 more)

### Community 7 - "processes.rs"
Cohesion: 0.16
Nodes (12): delays(), kill_after(), reopen(), resync(), s07_a_killed_process_leaves_a_whole_store(), s07_b_killed_process_leaves_a_whole_store(), s07_kill(), s12_a_two_processes_lose_nothing() (+4 more)

### Community 8 - "Provenance and Sources"
Cohesion: 0.09
Nodes (18): BlankReason, Confidence, ConfidenceOutOfRange, fact_json_roundtrip(), Locator, CharSpan, Page, TimeSpan (+10 more)

### Community 9 - "Audit Events"
Cohesion: 0.13
Nodes (20): allow_without_approver_is_unrepresentable(), AuditDecision, Allow, Deny, AuditEvent, AuditEventWire, AuditRecord, AuditResult (+12 more)

### Community 10 - "R0 Deterministic Rules"
Cohesion: 0.11
Nodes (32): amount(), clarify(), clause(), clauses(), clean_title(), clock(), dated(), DOC_CUES (+24 more)

### Community 11 - "envelope.rs"
Cohesion: 0.08
Nodes (35): Area, Circle, DatedValue, Document, Event, Membership, Person, Repeat (+27 more)

### Community 12 - "DAT-01 Membership and Migration"
Cohesion: 0.10
Nodes (37): Reason, Dependent, MovedAway, Revoked, Sim, create(), dependent_setup(), for_both! (+29 more)

### Community 13 - "DAT-01 Sync Scenarios"
Cohesion: 0.07
Nodes (32): run(), Dataset, Item, small_dataset_loads_and_has_canaries_and_partial_membership(), Act, act(), Create, Delete (+24 more)

### Community 14 - "Collaborator Handbook and Tasks"
Cohesion: 0.09
Nodes (30): ADR-010 Telemetry and audit (proposed), W-01..W-06 workflow cases, WFE-01 increment 1 execution report (withdrawn), G3 pilot checklist (draft), Real data in G3: owner decision pending, Agent prepares, person executes, owner decides, Handoff protocol, Human AI evaluation rubric (+22 more)

### Community 15 - "synthetic/verify.rs"
Cohesion: 0.23
Nodes (28): append_line(), a_reminder_follows_the_latest_decision_of_its_action(), a_reminder_must_match_one_completed_action(), a_succeeded_action_without_a_reminder_is_valid(), a_visible_reminder_must_match_circle_and_owner(), absent_optional_stores_are_skipped_not_failed(), allow_without_approver_is_a_refused_line(), an_invalid_reminder_window_is_rejected() (+20 more)

### Community 16 - "backup.dart"
Cohesion: 0.06
Nodes (30): _askCode, backupDue, backupMaxAgeDays, BackupPage, _BackupPageState, build, _busy, _code (+22 more)

### Community 17 - "Gen"
Cohesion: 0.23
Nodes (11): CircleInfo, document(), event(), Gen, generate(), memberships(), people(), persons() (+3 more)

### Community 18 - "Experiment Cards"
Cohesion: 0.11
Nodes (28): ADR-002 Data model and source of truth (proposed), Benchmark DAT-01 (data model and sync), S-08 byte criterion (reported metric, not a gate), ADR-003 Sync engine and conflict semantics (proposed), CRY-01 Group keys and membership, MLS (RFC 9420) group keys, K-08 Revocation while a device is offline, DAT-01 increment 3 raw bench and S-08 output (+20 more)

### Community 19 - "AppError"
Cohesion: 0.19
Nodes (11): App, member_name(), State, AppError, Backup, Capture, Corrupt, Due (+3 more)

### Community 20 - "Workflow"
Cohesion: 0.11
Nodes (22): ActionError, BlankValue, NoSource, ActionProposal, Approval, BlankValue, InconsistentWorkflow, opaque_string! (+14 more)

### Community 21 - "POL-01 Rego Oracle"
Cohesion: 0.14
Nodes (9): Decision, Engine, EXCLUDED_CATEGORIES, Request, is_view(), Oracle, input(), POLICY (+1 more)

### Community 22 - "AI-01 Router"
Cohesion: 0.11
Nodes (18): TaskResult, Validation, Failed, Valid, AuditRecord, Candidate, Gateway, Meta (+10 more)

### Community 23 - "App"
Cohesion: 0.17
Nodes (17): a_done_note_is_listed_and_can_be_opened_again(), a_note_that_repeats_comes_back_when_done_until_it_is_stopped(), App, buy(), Note, with_status(), confirm_due(), DueError (+9 more)

### Community 24 - "slice_check.rs"
Cohesion: 0.28
Nodes (17): capture_into_a_chosen_circle_keeps_the_citation(), capture_text_in_circle(), act_approved(), act_default_deny(), act_withheld_approval(), at(), capture_and_review(), cited_query() (+9 more)

### Community 25 - "Assist Task Contract"
Cohesion: 0.11
Nodes (26): CONTRACT_VERSION, Dated, Obj, ObjKind, Document, Event, Note, Task (+18 more)

### Community 26 - "background.dart"
Cohesion: 0.06
Nodes (31): backgroundSync, body, callbackDispatcher, dir, family, id, init, initialize (+23 more)

### Community 27 - "alt_a.rs"
Cohesion: 0.10
Nodes (9): ASync, AltC, CSync, frame_roundtrip_all_shapes(), Halves, on_a(), pack(), unpack() (+1 more)

### Community 28 - "backup_test.dart"
Cohesion: 0.07
Nodes (25): backup, call, calls, changed, _code, confirmed, dir, _error (+17 more)

### Community 29 - "cry01/src/lib.rs"
Cohesion: 0.13
Nodes (9): Device, join_ok(), join_tag(), key_bytes(), Public, Relay, Signed, verification_code() (+1 more)

### Community 30 - "vox01/src/lib.rs"
Cohesion: 0.15
Nodes (18): EN_TENS, EN_UNITS, IT_TENS, IT_UNITS, ms(), parse_vosk_lines(), parse_whisper_json(), Segment (+10 more)

### Community 31 - "llm.rs"
Cohesion: 0.16
Nodes (10): extract_system_prompt(), messages(), parse(), PROMPT_DOC, PROMPT_VERSION, system_prompt(), TOKENS_IN, TOKENS_OUT (+2 more)

### Community 32 - "alt_b.rs"
Cohesion: 0.09
Nodes (28): Derived, AltB, Batch, BSync, covered(), Cuts, cuts_on(), db() (+20 more)

### Community 33 - "Technical Report Vision"
Cohesion: 0.06
Nodes (46): Experimental release checklist, Non-negotiable gates before multi-person real data (§8.2), AR-01 Explicit domains and contracts, AR-02 Real local-first, AR-03 Deterministic convergence, AR-04 Circle boundaries enforced everywhere, AR-05 Encryption consistent with threat model, AR-06 Knowledge provenance (+38 more)

### Community 34 - "Scorecard Workflow"
Cohesion: 0.08
Nodes (23): permissions, runs-on, steps, jobs, analysis, name, on, branch_protection_rule (+15 more)

### Community 35 - "AI-01 Routing Tests"
Cohesion: 0.12
Nodes (18): c02_truncated_output_creates_nothing(), c03_evidence_not_in_input_is_rejected(), OBJECTS, user_message_follows_the_frozen_template(), Fake, nothing(), req(), cloud() (+10 more)

### Community 36 - "Cedar Engine"
Cohesion: 0.13
Nodes (6): CedarEngine, group(), Groups, POLICIES, SCHEMA, uid()

### Community 37 - "Flutter Pubspec"
Cohesion: 0.08
Nodes (25): dependencies, ffi, file_picker, flutter, flutter_local_notifications, flutter_localizations, geolocator, native_geofence (+17 more)

### Community 38 - "habit.rs"
Cohesion: 0.31
Nodes (12): a_regular_habit_is_proposed_one_interval_after_the_last_trip(), a_skip_moves_the_next_proposal_and_an_older_skip_does_not(), day(), Habit, MIN_TRIPS, next_due(), on(), RULES (+4 more)

### Community 39 - "vox01/examples/run.rs"
Cohesion: 0.16
Nodes (6): CPUS, docker(), mem_mib(), MEMORY, Run, golden_scripts_match_the_frozen_rules()

### Community 40 - "POL-01 Case Tests"
Cohesion: 0.36
Nodes (14): check(), p01_member_reads_own_circle(), p02_sibling_and_parent_are_denied(), p03_nested_circles_parent_owner_descends_view_only(), p04_restricted_and_secret_only_named(), p05_discover_is_separate_from_read_and_does_not_leak(), p06_missing_unknown_or_invalid_is_deny(), p07_untrusted_mutation_needs_approval() (+6 more)

### Community 41 - "cry01/tests/cases.rs"
Cohesion: 0.25
Nodes (9): family(), k01_k02_every_member_reads_and_a_stranger_does_not(), k02_an_unknown_author_or_a_forged_body_is_refused(), k03_k07_a_new_device_reads_later_data_and_needs_a_snapshot_for_earlier_data(), k04_k08_k11_a_removed_member_gets_nothing_new_and_is_refused_but_keeps_copies(), k09_k10_a_key_backup_reads_old_copies_only_and_a_lost_device_rejoins_from_a_snapshot(), metrics_at_two_and_five_members(), RUNS (+1 more)

### Community 42 - "Project Principles and Contributing"
Cohesion: 0.13
Nodes (18): AGENTS.md agent instructions, CI gate (.woodpecker/ci.yml, ci-local), regia_call C ABI (regia-mobile crate), CLAUDE.md (includes AGENTS.md), Code of Conduct (Contributor Covenant 2.1), Contributing guide, Definition of Done (report 9.2), Signed and signed-off commits (DCO) (+10 more)

### Community 43 - "Mobile Reminders Notifications"
Cohesion: 0.07
Nodes (24): _android, _askedExact, askExact, at, _details, doneAction, init, last (+16 more)

### Community 44 - "Workflow Tests"
Cohesion: 0.33
Nodes (17): a_refused_approval_ends_denied(), approval_for(), at(), context(), deserialisation_cannot_forge_an_approved_workflow(), evaluate(), execution_revalidates_expiry_proposal_binding_and_policy_context(), first_evaluation_binds_the_proposal_context() (+9 more)

### Community 45 - "iOS Runner"
Cohesion: 0.11
Nodes (6): AppDelegate, SceneDelegate, RunnerTests, Flutter, UIKit, XCTest

### Community 46 - "Timestamp"
Cohesion: 0.12
Nodes (25): BASE_MS, BASE_SECS, canary_marks_exactly_restricted_and_secret_and_they_are_never_server_readable(), cardinalities_match_the_declared_profile(), collect_sources(), covers_every_label_visibility_kind_and_date_role(), DAY, depth() (+17 more)

### Community 47 - "Replica"
Cohesion: 0.08
Nodes (9): CANARY, CLIENTS, SHARED, Error, Replica, Schema, V0, V1 (+1 more)

### Community 48 - "app.dart"
Cohesion: 0.06
Nodes (21): backupFiles, build, createState, _onboarding, onOnboarded, places, regia, share (+13 more)

### Community 49 - "HT-11 Regìa tried by other people for 14 days"
Cohesion: 0.06
Nodes (30): iOS launch screen assets, Regia mobile app (MVP-1 and MVP-2), Release APK signing key kept outside repository, Shopping lists and purchase-habit proposals, Shopping re-add proposal after three purchases, Install Regia on Android (tester guide), Local-only data, no account, no backup, allowBackup off, no sync in MVP-1 (+22 more)

### Community 50 - "golden.rs"
Cohesion: 0.42
Nodes (8): golden(), c01_r0_always_returns_a_valid_result(), c02_c03_bad_output_is_rejected(), c04_swapped_adapter_same_contract(), gateway(), golden_file_is_sound(), r0_has_no_dangerous_error_and_reports_its_pass_rate(), scorer_detects_each_dangerous_error()

### Community 51 - "CRY-01 results — reduced run for MVP-3 (2026-12-14)"
Cohesion: 0.20
Nodes (9): ADR-004 Key lifecycle, E2EE and MLS (proposed), Spike CRY-01 (group keys, planned), Cases, CRY-01 results — reduced run for MVP-3 (2026-12-14), Effect, Gate, Library facts, Metrics (+1 more)

### Community 52 - "parts.rs"
Cohesion: 0.14
Nodes (25): a_greeting_is_no_part_and_a_time_follows_its_day(), a_list_runs_on_until_a_date_or_a_new_cue(), a_name_must_be_a_whole_word_and_alone(), a_recurring_note_is_not_swallowed_by_a_list(), a_short_date_stays_with_its_note_in_either_order(), a_verb_ends_a_list_and_a_thing_to_buy_does_not(), blank_or_plain_text_is_at_most_one_part(), GREETINGS (+17 more)

### Community 54 - "r3.rs"
Cohesion: 0.16
Nodes (6): agent(), content(), get(), NUM_CTX, NUM_PREDICT, Ollama

### Community 55 - "POL-01 Latency and Requests"
Cohesion: 0.16
Nodes (14): Role, Guest, Member, Owner, main(), workload(), Context, engines() (+6 more)

### Community 56 - "src/family.rs"
Cohesion: 0.08
Nodes (23): Added, CHUNK, Closed, FAMILY, FamilyMember, FamilyStatus, Joiner, kind_of() (+15 more)

### Community 57 - "r4.rs"
Cohesion: 0.23
Nodes (3): add_tokens(), content(), Mistral

### Community 58 - "inspect.rs"
Cohesion: 0.21
Nodes (19): approver_label(), at(), audit(), audit_view_counts_refused(), audit_view_filters_by_circle_and_orders(), audit_view_rejects_forbidden_without_echoing_it(), AuditView, decision_label() (+11 more)

### Community 59 - "review.rs"
Cohesion: 0.13
Nodes (16): AreaFile, Args, ask_confirmation(), LineOutcome, Confirmed, NoProposal, NotApplicable, Refused (+8 more)

### Community 60 - "Risk register"
Cohesion: 0.07
Nodes (37): AR-11 Data portability, AR-12 Observability without exfiltration, R-01 CRDT + SQL + E2EE complexity unsustainable, R-02 Revocation misses offline devices and copies, R-03 Policy applied differently across surfaces, R-04 LLM invents facts, R-05 Prompt injection triggers external action, R-06 Retry duplicates remote mutation (+29 more)

### Community 61 - "Circle"
Cohesion: 0.18
Nodes (7): AltA, max_stamp(), Circle, s07_a_truncated_save_is_refused_or_a_prefix_and_always_resyncs(), s07_b_aborted_import_leaves_no_torn_state_and_resyncs(), seeded_writer(), session()

### Community 62 - "flow_test.dart"
Cohesion: 0.09
Nodes (20): added, assigned, call, closed, FakeCore, family, familyOf, gone (+12 more)

### Community 63 - "ShareError"
Cohesion: 0.14
Nodes (10): read(), Relay, random_bytes(), ShareError, Invalid, Network, NotApproved, Refused (+2 more)

### Community 64 - "POL-01 Oracle Tests"
Cohesion: 0.23
Nodes (5): ancestors(), Ids, ids(), request(), role()

### Community 65 - "Reminder Tests"
Cohesion: 0.35
Nodes (11): should_remind(), approve_and_complete(), at(), completed_allowed_action_gets_a_content_free_reminder(), ctx(), denied_action_never_schedules_a_reminder(), evaluate(), failed_execution_never_schedules_a_reminder() (+3 more)

### Community 66 - "Domain Slice Tests"
Cohesion: 0.44
Nodes (7): approval_from_another_circle_is_refused_leaving_the_state_unchanged(), approved_slice_records_an_allow_without_recording_content(), at(), audit(), denied_slice_never_executes_and_records_a_deny(), evaluate(), setup()

### Community 67 - "app/src/lib.rs"
Cohesion: 0.08
Nodes (25): a_corrected_note_keeps_its_date_and_source(), a_day_without_time_is_proposed_but_not_stored_as_a_due_date(), a_dictated_list_is_filed_after_confirmation_and_keeps_the_notes_source(), a_dictated_note_becomes_a_reminder_only_after_confirmation_and_survives_a_restart(), a_lost_identity_is_not_silently_replaced(), a_skipped_proposal_comes_back_one_interval_later(), a_torn_audit_line_stops_writes_and_changes_nothing(), an_undone_purchase_is_back_on_the_list_and_counts_once() (+17 more)

### Community 68 - "jsonl.rs"
Cohesion: 0.18
Nodes (18): a_missing_store_is_an_error(), append_line_creates_the_store_and_preserves_existing_lines(), content_free_reader_skips_forbidden_and_counts_refused(), ContentFreeRead, crlf_terminators_are_parsed_and_preserved_for_rewrites(), FORBIDDEN_TOKENS, JsonlReport, parse_line() (+10 more)

### Community 69 - "share/src/wire.rs"
Cohesion: 0.14
Nodes (14): DeviceKeys, a_member_reads_and_verifies_and_everyone_else_is_refused(), Body, Changes, Roster, Snapshot, MAX_PLAIN, Member (+6 more)

### Community 70 - "places.dart"
Cohesion: 0.10
Nodes (18): _add, _askName, build, _busy, createState, fences, init, initState (+10 more)

### Community 71 - "invite.rs"
Cohesion: 0.13
Nodes (6): Join, Invite, JoinRequest, PREFIX, secret_hash(), verification_code()

### Community 72 - "Confidentiality"
Cohesion: 0.15
Nodes (8): ALL, Confidentiality, Circle, Public, Restricted, Secret, UnknownLabel, title()

### Community 73 - "list.rs"
Cohesion: 0.19
Nodes (18): a_dictated_list_is_split_on_commas_and_conjunctions(), bare(), CUES, DATE_WORDS, date_words_are_left_out_of_items(), duplicates_are_dropped_by_key(), Items, items() (+10 more)

### Community 74 - "WorkflowEvent"
Cohesion: 0.07
Nodes (24): WorkflowState, ApprovalRequired, Approved, Compensated, Completed, ContextResolved, Denied, ExecutionStarted (+16 more)

### Community 75 - "Regìa roadmap"
Cohesion: 0.12
Nodes (25): ADR-012 Native clients versus cross-platform, Flutter + Rust core trial (apps/mobile), regia_call JSON-in JSON-out FFI (regia-mobile), CL-01 Client comparison, Device matrix (Windows, Android, iPhone+Mac, Arch), CL-01 reduced run (MVP-1, Flutter), apps/mobile/scripts/build-apk.sh Android APK build, CL-01 reduced run (ADR-012 trial evidence) (+17 more)

### Community 76 - "tests/backup.rs"
Cohesion: 0.33
Nodes (10): a_backup_restores_on_a_fresh_phone_and_the_same_code_keeps_working(), a_damaged_store_is_not_backed_up(), a_new_code_replaces_the_old_one_only_when_confirmed(), a_wrong_code_or_a_damaged_file_restores_nothing_and_writes_nothing(), kind(), no_backup_until_the_code_is_confirmed(), now(), phone_with_backup() (+2 more)

### Community 77 - "Request"
Cohesion: 0.05
Nodes (38): Request, AcceptSuggestion, AddItems, ApproveMember, Assign, BackupConfirm, BackupSaved, BackupSetup (+30 more)

### Community 78 - "Norm-1 Normalisation"
Cohesion: 0.24
Nodes (13): core(), EN_UNITS, everything_else_keeps_its_bytes(), IT_UNITS, normalise(), number(), pm_after(), spans() (+5 more)

### Community 79 - ".load"
Cohesion: 0.13
Nodes (17): a_habit_is_proposed_when_due_accepted_with_its_evidence_and_survives_a_restart(), Storage, Op, Accept, Add, Bought, Cancel, Complete (+9 more)

### Community 80 - "examples/backlog.rs"
Cohesion: 0.19
Nodes (5): main(), MAX_RATIO, P95_MS, report(), Outcome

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
Cohesion: 0.14
Nodes (13): CARGO_BUILD_JOBS, CARGO_HOME, CARGO_TERM_COLOR, RUSTDOCFLAGS, steps, commands, environment, image (+5 more)

### Community 86 - "Timestamp"
Cohesion: 0.12
Nodes (30): AreaError, BlankReason, NoSource, NotProposed, build_task(), canary_markers_are_refused_and_ordinary_words_are_not(), capture_text_with_source(), capture_voice_in_circle() (+22 more)

### Community 87 - "AI-01 AI gateway, task router and runtime evaluation"
Cohesion: 0.09
Nodes (35): ADR template, ADR-001 Shared Rust core perimeter (proposed), ADR-006 Modular monolith, storage and backend API (proposed), ADR-007 State machine and outbox vs Temporal (proposed), WF-03 workflow state machine (core/domain/src/workflow.rs), Spike WFE-01 (increment 1 withdrawn), ADR-008 AI gateway and task router (proposed), Experiment AI-01 (R0 baseline 117/124, 0 dangerous) (+27 more)

### Community 88 - "Task"
Cohesion: 0.20
Nodes (16): change_of(), events_of(), op_of(), shared_record(), task_id(), envelope(), is_item(), new_item() (+8 more)

### Community 89 - "Op"
Cohesion: 0.12
Nodes (16): loc(), main(), pct(), Run, run(), create(), main(), now_ms() (+8 more)

### Community 90 - "examples/capture.rs"
Cohesion: 0.21
Nodes (10): Args, join_segments(), main(), parse_args(), read_text(), read_voice(), seg(), Segment (+2 more)

### Community 91 - "Experiment Issue Template"
Cohesion: 0.17
Nodes (11): label, placeholder, body, attributes, id, type, validations, description (+3 more)

### Community 92 - "Feature Request Template"
Cohesion: 0.17
Nodes (11): description, label, body, attributes, id, type, validations, description (+3 more)

### Community 93 - "src/reminder.rs"
Cohesion: 0.20
Nodes (12): at(), identity_is_the_action_identity(), invalid_window_is_unrepresentable(), InvalidReminderWindow, json_roundtrip(), only_a_completed_allowed_action_is_due(), record(), record_has_no_content_fields() (+4 more)

### Community 94 - "POL-01 Actions"
Cohesion: 0.17
Nodes (10): Action, .ALL, Create, Delete, Discover, Execute, Export, Read (+2 more)

### Community 95 - "tests/family.rs"
Cohesion: 0.20
Nodes (25): a_concurrent_change_is_resolved_by_relay_order_and_shown(), a_correction_and_an_undo_reach_the_others(), a_family_shares_the_list_and_assigned_reminders_and_nothing_else(), a_lost_answer_to_a_removal_does_not_block_the_family(), a_member_cannot_overwrite_what_was_never_shared_nor_sign_for_others(), a_member_who_leaves_and_joins_again_does_not_bring_back_what_was_bought(), a_new_phone_starts_from_the_snapshot_and_keeps_the_persons_reminders(), a_removed_member_gets_nothing_new_and_keeps_the_unsent_changes() (+17 more)

### Community 96 - "ADR Proposal Template"
Cohesion: 0.18
Nodes (10): label, body, attributes, id, type, validations, description, labels (+2 more)

### Community 97 - "dat01/src/wire.rs"
Cohesion: 0.29
Nodes (12): Msg, Have, Ops, BINARY_TAG, compact_encoding_is_smaller_than_json(), decode(), empty_message_is_refused(), encode() (+4 more)

### Community 98 - "Due"
Cohesion: 0.13
Nodes (12): left_out(), Due, Ask, At, Day, Nothing, Chosen, Day (+4 more)

### Community 99 - "background_test.dart"
Cohesion: 0.13
Nodes (10): call, Core, family, item, last, main, offline, ops (+2 more)

### Community 100 - "Dependency Review Workflow"
Cohesion: 0.20
Nodes (9): jobs, review, name, on, permissions, contents, runs-on, steps (+1 more)

### Community 102 - "DAT-01 Increment 4 Tests"
Cohesion: 0.25
Nodes (8): S-08 small backlog tests, DAT-01 increment 4 test run, Hybrid logical clock ordering and device tie-break, S-09/S-10 membership revocation and circle move tests (alt A, B, C), S-06 schema migration tests (alt A, B, C), S-07/S-12 killed and concurrent process tests, S-01..S-05, S-11 offline sync and conflict tests, Compact wire encoding with JSON oracle roundtrip

### Community 103 - "POL-01 Results"
Cohesion: 0.39
Nodes (5): POL-01 raw latency output, Cedar policy engine (cedar-policy 4.14.1), Hand-written policy oracle (differential fixture), POL-01 results, Rego via regorus 0.15.0

### Community 104 - "in-docker.sh"
Cohesion: 0.67
Nodes (5): in_container(), MSYS_NO_PATHCONV, runner(), in-docker.sh script, sync_inputs()

### Community 105 - "Markdownlint Config"
Cohesion: 0.20
Nodes (9): config, default, MD013, MD024, MD033, MD041, MD060, ignores (+1 more)

### Community 106 - "idempotency.rs"
Cohesion: 0.32
Nodes (9): at(), context(), Ledger, proposal(), ready(), repeated_approval_and_completion_events_are_refused(), Setup, w03_retry_after_reconciliation_keeps_one_effect() (+1 more)

### Community 107 - "recovery.rs"
Cohesion: 0.28
Nodes (10): a_mistyped_code_is_invalid_not_refused(), another_code_or_a_damaged_file_opens_nothing(), generate(), identity(), MAX_PLAIN, open(), recipient_of(), Recovery (+2 more)

### Community 108 - "deserialize"
Cohesion: 0.11
Nodes (13): every_field_is_required(), header(), json_roundtrip(), ObjectHeader, unknown_fields_are_rejected(), Provenance, Sourced, Unsourced (+5 more)

### Community 109 - "share_test.dart"
Cohesion: 0.13
Nodes (8): bridge, FakeShare, field, incoming, main, now, pump, sent

### Community 110 - "Crate Manifests"
Cohesion: 0.31
Nodes (10): regia-app, regia-assist, regia-domain, regia-mobile, regia-relay, regia-share, regia-spike-ai01, regia-spike-dat01 (+2 more)

### Community 111 - "extract.rs"
Cohesion: 0.16
Nodes (8): hh_mm(), Args, ask(), main(), parse_args(), parse_offset(), review(), rfc3339()

### Community 112 - "due.rs"
Cohesion: 0.23
Nodes (16): a_recurring_phrase_asks_instead_of_becoming_one_date(), a_repetition_a_step_cannot_say_is_asked_not_guessed(), a_repetition_is_read_with_its_step_and_first_time(), an_evening_hour_is_not_read_as_the_morning(), bare(), is_period(), is_span(), period() (+8 more)

### Community 113 - "family.dart"
Cohesion: 0.09
Nodes (19): _approve, _ask, build, _busy, _check, _create, createState, family (+11 more)

### Community 114 - "wfe01/tests/cases.rs"
Cohesion: 0.14
Nodes (19): ApprovalRequirement, NotRequired, Required, Payload, at(), context(), main(), proposal() (+11 more)

### Community 115 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 116 - "score.rs"
Cohesion: 0.18
Nodes (17): arg(), detail(), main(), pct(), tag(), Golden, dangerous(), date_keys() (+9 more)

### Community 117 - "id.rs"
Cohesion: 0.18
Nodes (4): IdError, Malformed, WrongVersion, typed_id!

### Community 118 - "Object"
Cohesion: 0.11
Nodes (20): Envelope, non_blank(), Object, Area, Circle, Document, Event, Membership (+12 more)

### Community 119 - "fs"
Cohesion: 0.28
Nodes (4): files(), invalid_fixtures_are_refused_for_the_stated_reason(), REFUSED, valid_fixtures_roundtrip_exactly()

### Community 120 - "query.rs"
Cohesion: 0.29
Nodes (7): Args, assertion_name(), clock(), format_locator(), load_area_names(), main(), parse_args()

### Community 126 - "view.rs"
Cohesion: 0.19
Nodes (11): other_circles_are_withheld_but_public_and_circle_are_shown(), ReadDecision, Show, Withheld, ReadView, restricted_and_secret_with_canary_are_withheld_even_in_an_allowed_circle(), task(), visible_output_never_contains_a_canary_from_a_withheld_object() (+3 more)

### Community 127 - "WorkflowEvent"
Cohesion: 0.13
Nodes (15): WorkflowEvent, ApprovalRequired, Approved, Compensated, Completed, ContextResolved, Denied, ExecutionStarted (+7 more)

### Community 128 - "places_test.dart"
Cohesion: 0.10
Nodes (14): PlaceError, RegiaError, addPlace, enterText, FakePhone, main, names, pump (+6 more)

### Community 135 - "src/backup.rs"
Cohesion: 0.15
Nodes (13): App, BACKUP, BackupStatus, Bundle, FORMAT, read_text(), Setup, stage() (+5 more)

### Community 137 - "Value"
Cohesion: 0.15
Nodes (19): APP, at(), captured(), done(), fail(), Failure, family(), maybe() (+11 more)

### Community 138 - "call"
Cohesion: 0.31
Nodes (9): backup(), call(), error_json(), handle(), regia_call(), regia_free(), repeating(), shopping() (+1 more)

### Community 140 - "main"
Cohesion: 0.25
Nodes (9): arg(), main(), pct(), check_wav_format(), sha256_hex(), wav_duration_ms(), only_16_khz_mono_pcm16_is_accepted(), transcript_schema_is_strict_and_hashes_are_hex() (+1 more)

### Community 141 - "client.rs"
Cohesion: 0.15
Nodes (7): Epoch, Pending, Pulled, Sealed, Seq, Token, Secret

### Community 142 - "done.dart"
Cohesion: 0.15
Nodes (9): RegiaApp, _RegiaAppState, build, createState, DonePage, _DonePageState, notes, HomePage (+1 more)

### Community 143 - "BackupError"
Cohesion: 0.33
Nodes (6): BackupError, NotConfirmed, NotEmpty, NotSetUp, Unreadable, WrongCode

### Community 144 - "value"
Cohesion: 0.15
Nodes (12): description, label, value, body, attributes, id, type, validations (+4 more)

### Community 145 - "normalize"
Cohesion: 0.29
Nodes (7): normalize(), number_words(), word_errors(), normalisation_follows_the_frozen_rules(), spelled_numbers(), word_error_rate_counts_substitutions_deletions_insertions(), words()

### Community 146 - "setup.sh"
Cohesion: 0.53
Nodes (5): check(), fetch(), MSYS_NO_PATHCONV, setup.sh script, tree_sha()

### Community 147 - "messages.rs"
Cohesion: 0.33
Nodes (8): Case, cases(), dangerous(), matches(), Part, read(), the_message_set_is_sound(), the_rules_on_the_message_set()

### Community 148 - "PolicyVersion"
Cohesion: 0.27
Nodes (3): BlankPolicyVersion, PolicyVersion, String

### Community 149 - "format.dart"
Cohesion: 0.17
Nodes (10): after, agenda, day, _days, describe, groups, l, _months (+2 more)

### Community 151 - "share.dart"
Cohesion: 0.18
Nodes (9): channel, cleanShared, maxShared, messageFor, nativeShare, runes, ShareBridge, _stamp (+1 more)

### Community 153 - "Product hypothesis"
Cohesion: 0.25
Nodes (6): Before any external paying user, Price to test, Product hypothesis, What would confirm or refute it, Who and what, Cinque domande a 8-10 genitori

### Community 154 - "AI-01: the message set `messages-v1`"
Cohesion: 0.33
Nodes (5): AI-01: the message set `messages-v1`, Limits, Results, Score, Set

### Community 155 - "reminders.rs"
Cohesion: 0.33
Nodes (4): Args, main(), parse_args(), parse_now()

### Community 156 - "HT-12 — Mettere in funzione il relay della famiglia"
Cohesion: 0.20
Nodes (10): Comandi, Criteri di accettazione, Dove finisce il risultato, Evidenze da conservare, HT-12 — Mettere in funzione il relay della famiglia, Input e prerequisiti, Obiettivo, Perché serve una persona (+2 more)

### Community 157 - "offsetdatetime"
Cohesion: 0.25
Nodes (4): R0, .ID, .VERSION, Expect

### Community 158 - "examples/verify.rs"
Cohesion: 0.39
Nodes (3): Args, main(), parse_args()

### Community 159 - "examples/audit.rs"
Cohesion: 0.48
Nodes (3): Args, main(), parse_args()

## Knowledge Gaps
- **717 isolated node(s):** `Month`, `Blank`, `Serialise`, `regia-spike-cry01`, `MSYS_NO_PATHCONV` (+712 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1246 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Timestamp` connect `Timestamp` to `Slice and Fingerprint Tests`, `Act and Reminders Example`, `Audit Events`, `envelope.rs`, `synthetic/verify.rs`, `Gen`, `AppError`, `Workflow`, `App`, `slice_check.rs`, `reminders.rs`, `Workflow Tests`, `Timestamp`, `src/family.rs`, `inspect.rs`, `Reminder Tests`, `Domain Slice Tests`, `app/src/lib.rs`, `jsonl.rs`, `share/src/wire.rs`, `.load`, `Task`, `examples/capture.rs`, `src/reminder.rs`, `tests/family.rs`, `idempotency.rs`, `wfe01/tests/cases.rs`?**
  _High betweenness centrality (0.063) - this node is a cross-community bridge._
- **Are the 15 inferred relationships involving `Timestamp` (e.g. with `.assign()` and `.share()`) actually correct?**
  _`Timestamp` has 15 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Month`, `Blank`, `Serialise` to the rest of the system?**
  _717 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Slice and Fingerprint Tests` be split into smaller, more focused modules?**
  _Cohesion score 0.12944523470839261 - nodes in this community are weakly interconnected._
- **Why does `Regìa roadmap` connect `Regìa roadmap` to `Technical Report Vision`, `Project Principles and Contributing`, `Collaborator Handbook and Tasks`, `HT-11 Regìa tried by other people for 14 days`, `CRY-01 results — reduced run for MVP-3 (2026-12-14)`, `AI-01 AI gateway, task router and runtime evaluation`, `Product hypothesis`, `Risk register`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Should `relay/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07387387387387387 - nodes in this community are weakly interconnected._
- **Why does `Collaborator handbook` connect `Collaborator Handbook and Tasks` to `POL-01 Results`, `Project Principles and Contributing`, `Regìa roadmap`, `HT-11 Regìa tried by other people for 14 days`, `AI-01 AI gateway, task router and runtime evaluation`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._