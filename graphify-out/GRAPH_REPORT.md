# Graph Report - regia  (2026-12-23)

## Corpus Check
- 270 files · ~178,187 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 61 file(s) not represented in the graph (top: (none) 15, .xml 8, .jsonl 8)

## Summary
- 3247 nodes · 7884 edges · 155 communities (136 shown, 19 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 399 edges (avg confidence: 0.85)
- Token cost: 414,020 input · 0 output

## Graph Freshness
- Built from commit: `ef15577b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Slice and Fingerprint Tests
- relay/src/lib.rs
- Act and Reminders Example
- Mobile FFI Dart Bindings
- Device
- DAT-01 Alt B Op Log
- home.dart
- main.dart
- Provenance and Sources
- Audit Events
- R0 Deterministic Rules
- domain/src/lib.rs
- DAT-01 Membership and Migration
- DAT-01 Sync Scenarios
- Collaborator Handbook and Tasks
- Synthetic Store Verification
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
- Audit and Reminder Inspection
- Reminder Records
- AltB
- Technical Report Vision
- Scorecard Workflow
- AI-01 Routing Tests
- Cedar Engine
- Flutter Pubspec
- jsonl.rs
- vox01/examples/run.rs
- POL-01 Case Tests
- id.rs
- Project Principles and Contributing
- Mobile Reminders Notifications
- Workflow Tests
- iOS Runner
- Timestamp
- vox01/src/lib.rs
- app.dart
- Install Regia on Android (tester guide)
- golden.rs
- ObjectHeader
- parts.rs
- Read View Decisions
- llm.rs
- POL-01 Latency and Requests
- src/family.rs
- examples/capture.rs
- examples/verify.rs
- DeviceKeys
- Risk register
- extract.rs
- Flutter Flow Tests
- ShareError
- POL-01 Oracle Tests
- Reminder Tests
- Domain Slice Tests
- app/src/lib.rs
- body
- share/src/wire.rs
- places.dart
- invite.rs
- Confidentiality
- query.rs
- Workflow Events
- Regìa roadmap
- tests/backup.rs
- Request
- Norm-1 Normalisation
- background_test.dart
- examples/backlog.rs
- Dependabot Config
- Human Task Issue Template
- PR Title Workflow
- AI-01 Adapter Contract
- Woodpecker CI Pipeline
- Timestamp
- AI-01 AI gateway, task router and runtime evaluation
- ServiceOutcome
- Replica
- dat01/src/wire.rs
- Experiment Issue Template
- Feature Request Template
- BackupError
- POL-01 Actions
- tests/family.rs
- ADR Proposal Template
- report.rs
- HT-12 — Mettere in funzione il relay della famiglia
- CRY-01 results — reduced run for MVP-3 (2026-12-14)
- Dependency Review Workflow
- regia-spike-cry01
- DAT-01 Increment 4 Tests
- POL-01 Results
- in-docker.sh
- Markdownlint Config
- idempotency.rs
- recovery.rs
- r3.rs
- WorkflowState
- Crate Manifests
- habit.rs
- due.rs
- family.dart
- wfe01/tests/cases.rs
- contact_links
- cry01/tests/cases.rs
- ai01/examples/run.rs
- SchemaError
- setup.sh
- ServerVisibility
- MainActivity.kt
- build-apk.sh
- build-rust-android.sh
- make-keystore.sh
- reminders.rs
- PolicyVersion
- places_test.dart
- regia-spike-vox01
- src/backup.rs
- Value
- rust/src/lib.rs
- deploy.sh
- tests/fingerprint.rs
- R0
- voice_dates.rs
- DateRole
- processes.rs
- r4.rs
- adapters.rs
- Op
- main
- regia.dart
- package:flutter/material.dart
- normalize
- Payload
- Reversibility
- PlaceError

## God Nodes (most connected - your core abstractions)
1. `Timestamp` - 111 edges
2. `AppError` - 90 edges
3. `Circle` - 84 edges
4. `Device` - 56 edges
5. `Task` - 54 edges
6. `Workflow` - 51 edges
7. `AltB` - 46 edges
8. `Confidentiality` - 43 edges
9. `Object` - 42 edges
10. `AuditEvent` - 42 edges

## Surprising Connections (you probably didn't know these)
- `golden_scripts_match_the_frozen_rules()` --calls--> `count()`  [INFERRED]
  spikes/vox01/tests/scoring.rs → backend/relay/src/lib.rs
- `ADR-009 AI providers and runtimes (proposed)` --references--> `regia-assist crate (norm-1, R0, due-date proposal)`  [INFERRED]
  docs/adr/009-ai-providers-runtimes.md → README.md
- `run()` --references--> `Timestamp`  [INFERRED]
  spikes/ai01/examples/extract.rs → core/domain/src/entity.rs
- `create()` --calls--> `random_secret()`  [INFERRED]
  backend/relay/src/lib.rs → core/share/src/invite.rs
- `join()` --calls--> `random_secret()`  [INFERRED]
  backend/relay/src/lib.rs → core/share/src/invite.rs

## Import Cycles
- 1-file cycle: `spikes/ai01/tests/common/mod.rs -> spikes/ai01/tests/common/mod.rs`
- 2-file cycle: `core/app/src/backup.rs -> core/app/src/lib.rs -> core/app/src/backup.rs`
- 2-file cycle: `core/domain/src/envelope.rs -> core/domain/src/lib.rs -> core/domain/src/envelope.rs`
- 2-file cycle: `core/share/src/lib.rs -> core/share/src/wire.rs -> core/share/src/lib.rs`
- 2-file cycle: `core/share/src/client.rs -> core/share/src/lib.rs -> core/share/src/client.rs`
- 2-file cycle: `core/share/src/invite.rs -> core/share/src/lib.rs -> core/share/src/invite.rs`
- 2-file cycle: `core/share/src/keys.rs -> core/share/src/lib.rs -> core/share/src/keys.rs`
- 2-file cycle: `core/app/src/family.rs -> core/app/src/lib.rs -> core/app/src/family.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/visibility.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/reminder.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/view.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/fingerprint.rs -> core/domain/src/lib.rs -> core/domain/src/fingerprint.rs`
- 2-file cycle: `core/domain/src/audit.rs -> core/domain/src/lib.rs -> core/domain/src/audit.rs`
- 2-file cycle: `core/domain/src/id.rs -> core/domain/src/lib.rs -> core/domain/src/id.rs`
- 2-file cycle: `core/domain/src/label.rs -> core/domain/src/lib.rs -> core/domain/src/label.rs`
- 3-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs`
- 3-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/visibility.rs -> core/domain/src/lib.rs`
- 3-file cycle: `core/domain/src/label.rs -> core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/label.rs`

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

## Communities (155 total, 19 thin omitted)

### Community 0 - "Slice and Fingerprint Tests"
Cohesion: 0.17
Nodes (16): CONTEXT_DOMAIN, context_fingerprint_is_deterministic_and_binding(), digest(), domains_are_separated(), FingerprintError, Blank, Serialise, hex() (+8 more)

### Community 1 - "relay/src/lib.rs"
Cohesion: 0.08
Nodes (34): activate(), admin(), After, app(), bearer(), bump(), Caller, count() (+26 more)

### Community 2 - "Act and Reminders Example"
Cohesion: 0.14
Nodes (25): Args, ask_approval(), DEFAULT_POLICY_HASH, DEFAULT_PROPOSAL_HASH, DEMO_APPROVER, DEMO_PRINCIPAL, drive(), due_hint() (+17 more)

### Community 3 - "Mobile FFI Dart Bindings"
Cohesion: 0.02
Nodes (97): acceptSuggestion, addItems, admin, approveMember, assign, assigned, assignedTo, at (+89 more)

### Community 4 - "Device"
Cohesion: 0.12
Nodes (8): actor(), decode(), device_of(), encode(), unseen_writers(), Device, Hlc, Sim<R>

### Community 5 - "DAT-01 Alt B Op Log"
Cohesion: 0.07
Nodes (43): cuts_of(), derive(), derive_vis(), Derived, live(), SEP, taint(), Batch (+35 more)

### Community 6 - "home.dart"
Cohesion: 0.04
Nodes (42): _accept, _actions, _addItems, _backupDue, backupFiles, _bought, build, _capture (+34 more)

### Community 7 - "main.dart"
Cohesion: 0.13
Nodes (6): dir, main, regia, reminders, seen, startError

### Community 8 - "Provenance and Sources"
Cohesion: 0.09
Nodes (18): BlankReason, Confidence, ConfidenceOutOfRange, fact_json_roundtrip(), Locator, CharSpan, Page, TimeSpan (+10 more)

### Community 9 - "Audit Events"
Cohesion: 0.13
Nodes (20): allow_without_approver_is_unrepresentable(), AuditDecision, Allow, Deny, AuditEvent, AuditEventWire, AuditRecord, AuditResult (+12 more)

### Community 10 - "R0 Deterministic Rules"
Cohesion: 0.13
Nodes (35): amount(), clause(), clauses(), clean_title(), clock(), dated(), digits(), DOC_CUES (+27 more)

### Community 11 - "domain/src/lib.rs"
Cohesion: 0.08
Nodes (35): AreaFile, Area, Circle, DatedValue, Document, Event, Membership, Person (+27 more)

### Community 12 - "DAT-01 Membership and Migration"
Cohesion: 0.11
Nodes (34): Sim, create(), dependent_setup(), for_both!, move_world(), mv(), NEW, OLD (+26 more)

### Community 13 - "DAT-01 Sync Scenarios"
Cohesion: 0.07
Nodes (33): Dataset, Item, Act, act(), Create, Delete, Offline, Online (+25 more)

### Community 14 - "Collaborator Handbook and Tasks"
Cohesion: 0.10
Nodes (29): W-01..W-06 workflow cases, WFE-01 increment 1 execution report (withdrawn), G3 pilot checklist (draft), Real data in G3: owner decision pending, Agent prepares, person executes, owner decides, Handoff protocol, Human AI evaluation rubric, Safety gate that overrides the rubric score (+21 more)

### Community 15 - "Synthetic Store Verification"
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
Cohesion: 0.17
Nodes (11): App, member_name(), State, SyncReport, AppError, Backup, Capture, Corrupt (+3 more)

### Community 20 - "Workflow"
Cohesion: 0.12
Nodes (17): ActionProposal, Approval, InconsistentWorkflow, opaque_string!, TransitionContext, TransitionError, ApprovalMissing, ApprovalOutsideWindow (+9 more)

### Community 21 - "POL-01 Rego Oracle"
Cohesion: 0.18
Nodes (6): Decision, Engine, Request, input(), POLICY, RegoEngine

### Community 22 - "AI-01 Router"
Cohesion: 0.11
Nodes (18): TaskResult, Validation, Failed, Valid, AuditRecord, Candidate, Gateway, Meta (+10 more)

### Community 23 - "App"
Cohesion: 0.17
Nodes (20): kind_of(), a_habit_is_proposed_when_due_accepted_with_its_evidence_and_survives_a_restart(), App, Storage, buy(), envelope(), is_item(), new_item() (+12 more)

### Community 24 - "slice_check.rs"
Cohesion: 0.33
Nodes (16): capture_text_in_circle(), act_approved(), act_default_deny(), act_withheld_approval(), at(), capture_and_review(), cited_query(), evaluate_to_policy() (+8 more)

### Community 25 - "Assist Task Contract"
Cohesion: 0.14
Nodes (21): CONTRACT_VERSION, Dated, Obj, ObjKind, Document, Event, Note, Task (+13 more)

### Community 26 - "background.dart"
Cohesion: 0.07
Nodes (25): backgroundSync, body, callbackDispatcher, dir, init, initialize, manager, maxPlaces (+17 more)

### Community 27 - "alt_a.rs"
Cohesion: 0.08
Nodes (13): AltA, ASync, changed_objs(), max_stamp(), AltC, CSync, frame_roundtrip_all_shapes(), Halves (+5 more)

### Community 28 - "backup_test.dart"
Cohesion: 0.07
Nodes (25): backup, call, calls, changed, _code, confirmed, dir, _error (+17 more)

### Community 29 - "cry01/src/lib.rs"
Cohesion: 0.19
Nodes (8): join_ok(), join_tag(), key_bytes(), Public, Relay, Signed, verification_code(), k02_joining_needs_the_pairing_secret_and_a_matching_verification_code()

### Community 30 - "Audit and Reminder Inspection"
Cohesion: 0.21
Nodes (19): approver_label(), at(), audit(), audit_view_counts_refused(), audit_view_filters_by_circle_and_orders(), audit_view_rejects_forbidden_without_echoing_it(), AuditView, decision_label() (+11 more)

### Community 31 - "Reminder Records"
Cohesion: 0.20
Nodes (12): at(), identity_is_the_action_identity(), invalid_window_is_unrepresentable(), InvalidReminderWindow, json_roundtrip(), only_a_completed_allowed_action_is_due(), record(), record_has_no_content_fields() (+4 more)

### Community 32 - "AltB"
Cohesion: 0.18
Nodes (5): AltB, max_stored_hlc(), SCHEMA, sql(), index_entry()

### Community 33 - "Technical Report Vision"
Cohesion: 0.06
Nodes (47): Experimental release checklist, Non-negotiable gates before multi-person real data (§8.2), AR-01 Explicit domains and contracts, AR-02 Real local-first, AR-03 Deterministic convergence, AR-04 Circle boundaries enforced everywhere, AR-05 Encryption consistent with threat model, AR-07 Governed agent (+39 more)

### Community 34 - "Scorecard Workflow"
Cohesion: 0.08
Nodes (23): permissions, runs-on, steps, jobs, analysis, name, on, branch_protection_rule (+15 more)

### Community 35 - "AI-01 Routing Tests"
Cohesion: 0.19
Nodes (14): Fake, nothing(), req(), cloud(), cloud_runs_only_with_consent(), local_failing(), r01_secret_with_only_cloud_stops(), r02_restricted_never_falls_back_to_cloud() (+6 more)

### Community 36 - "Cedar Engine"
Cohesion: 0.14
Nodes (6): CedarEngine, group(), Groups, POLICIES, SCHEMA, uid()

### Community 37 - "Flutter Pubspec"
Cohesion: 0.08
Nodes (25): dependencies, ffi, file_picker, flutter, flutter_local_notifications, flutter_localizations, geolocator, native_geofence (+17 more)

### Community 38 - "jsonl.rs"
Cohesion: 0.18
Nodes (18): a_missing_store_is_an_error(), append_line_creates_the_store_and_preserves_existing_lines(), content_free_reader_skips_forbidden_and_counts_refused(), ContentFreeRead, crlf_terminators_are_parsed_and_preserved_for_rewrites(), FORBIDDEN_TOKENS, JsonlReport, parse_line() (+10 more)

### Community 39 - "vox01/examples/run.rs"
Cohesion: 0.16
Nodes (6): CPUS, docker(), mem_mib(), MEMORY, Run, golden_scripts_match_the_frozen_rules()

### Community 40 - "POL-01 Case Tests"
Cohesion: 0.36
Nodes (14): check(), p01_member_reads_own_circle(), p02_sibling_and_parent_are_denied(), p03_nested_circles_parent_owner_descends_view_only(), p04_restricted_and_secret_only_named(), p05_discover_is_separate_from_read_and_does_not_leak(), p06_missing_unknown_or_invalid_is_deny(), p07_untrusted_mutation_needs_approval() (+6 more)

### Community 41 - "id.rs"
Cohesion: 0.14
Nodes (5): IdError, Malformed, WrongVersion, typed_id!, Secret

### Community 42 - "Project Principles and Contributing"
Cohesion: 0.11
Nodes (22): AGENTS.md agent instructions, CI gate (.woodpecker/ci.yml, ci-local), iOS launch screen assets, regia_call C ABI (regia-mobile crate), Regia mobile app (MVP-1 and MVP-2), Release APK signing key kept outside repository, Shopping lists and purchase-habit proposals, CLAUDE.md (includes AGENTS.md) (+14 more)

### Community 43 - "Mobile Reminders Notifications"
Cohesion: 0.08
Nodes (20): _android, _askedExact, askExact, at, _details, init, _last, nearbyId (+12 more)

### Community 44 - "Workflow Tests"
Cohesion: 0.33
Nodes (17): a_refused_approval_ends_denied(), approval_for(), at(), context(), deserialisation_cannot_forge_an_approved_workflow(), evaluate(), execution_revalidates_expiry_proposal_binding_and_policy_context(), first_evaluation_binds_the_proposal_context() (+9 more)

### Community 45 - "iOS Runner"
Cohesion: 0.11
Nodes (6): AppDelegate, SceneDelegate, RunnerTests, Flutter, UIKit, XCTest

### Community 46 - "Timestamp"
Cohesion: 0.11
Nodes (27): BASE_MS, BASE_SECS, canary_marks_exactly_restricted_and_secret_and_they_are_never_server_readable(), capture_into_a_chosen_circle_keeps_the_citation(), cardinalities_match_the_declared_profile(), collect_sources(), covers_every_label_visibility_kind_and_date_role(), DAY (+19 more)

### Community 47 - "vox01/src/lib.rs"
Cohesion: 0.15
Nodes (18): EN_TENS, EN_UNITS, IT_TENS, IT_UNITS, ms(), parse_vosk_lines(), parse_whisper_json(), Segment (+10 more)

### Community 48 - "app.dart"
Cohesion: 0.11
Nodes (13): backupFiles, build, createState, _onboarding, onOnboarded, places, regia, RegiaApp (+5 more)

### Community 49 - "Install Regia on Android (tester guide)"
Cohesion: 0.09
Nodes (19): Shopping re-add proposal after three purchases, Install Regia on Android (tester guide), Local-only data, no account, no backup, Criteri di accettazione, HT-13 — La famiglia usa Regìa per 14 giorni, Input e prerequisiti, Limiti noti, Obiettivo (+11 more)

### Community 50 - "golden.rs"
Cohesion: 0.42
Nodes (8): golden(), c01_r0_always_returns_a_valid_result(), c02_c03_bad_output_is_rejected(), c04_swapped_adapter_same_contract(), gateway(), golden_file_is_sound(), r0_has_no_dangerous_error_and_reports_its_pass_rate(), scorer_detects_each_dangerous_error()

### Community 51 - "ObjectHeader"
Cohesion: 0.25
Nodes (9): every_field_is_required(), header(), json_roundtrip(), ObjectHeader, unknown_fields_are_rejected(), Fact, Provenance, Sourced (+1 more)

### Community 52 - "parts.rs"
Cohesion: 0.10
Nodes (35): a_dictated_list_is_split_on_commas_and_conjunctions(), bare(), CUES, DATE_WORDS, date_words_are_left_out_of_items(), duplicates_are_dropped_by_key(), Items, items() (+27 more)

### Community 53 - "Read View Decisions"
Cohesion: 0.15
Nodes (15): TaskStatus, Cancelled, Done, Open, other_circles_are_withheld_but_public_and_circle_are_shown(), ReadDecision, Show, Withheld (+7 more)

### Community 54 - "llm.rs"
Cohesion: 0.16
Nodes (10): extract_system_prompt(), messages(), parse(), PROMPT_DOC, PROMPT_VERSION, system_prompt(), TOKENS_IN, TOKENS_OUT (+2 more)

### Community 55 - "POL-01 Latency and Requests"
Cohesion: 0.16
Nodes (14): Role, Guest, Member, Owner, main(), workload(), Context, engines() (+6 more)

### Community 56 - "src/family.rs"
Cohesion: 0.06
Nodes (27): Added, change_of(), CHUNK, events_of(), FAMILY, Joiner, MAX_INVITES, no_family() (+19 more)

### Community 57 - "examples/capture.rs"
Cohesion: 0.23
Nodes (10): Args, join_segments(), main(), parse_args(), read_text(), read_voice(), seg(), Segment (+2 more)

### Community 58 - "examples/verify.rs"
Cohesion: 0.39
Nodes (3): Args, main(), parse_args()

### Community 60 - "Risk register"
Cohesion: 0.07
Nodes (37): AR-06 Knowledge provenance, AR-12 Observability without exfiltration, AR-15 Verifiable security, R-02 Revocation misses offline devices and copies, R-03 Policy applied differently across surfaces, R-04 LLM invents facts, R-05 Prompt injection triggers external action, R-06 Retry duplicates remote mutation (+29 more)

### Community 61 - "extract.rs"
Cohesion: 0.18
Nodes (8): hh_mm(), Args, ask(), main(), parse_args(), parse_offset(), review(), rfc3339()

### Community 62 - "Flutter Flow Tests"
Cohesion: 0.10
Nodes (17): added, assigned, call, FakeCore, family, familyOf, _item, main (+9 more)

### Community 63 - "ShareError"
Cohesion: 0.12
Nodes (8): Epoch, Pending, Pulled, read(), Relay, Sealed, Seq, Token

### Community 64 - "POL-01 Oracle Tests"
Cohesion: 0.21
Nodes (5): ancestors(), Ids, ids(), request(), role()

### Community 65 - "Reminder Tests"
Cohesion: 0.35
Nodes (11): should_remind(), approve_and_complete(), at(), completed_allowed_action_gets_a_content_free_reminder(), ctx(), denied_action_never_schedules_a_reminder(), evaluate(), failed_execution_never_schedules_a_reminder() (+3 more)

### Community 66 - "Domain Slice Tests"
Cohesion: 0.28
Nodes (11): RiskClass, Critical, Elevated, Low, approval_from_another_circle_is_refused_leaving_the_state_unchanged(), approved_slice_records_an_allow_without_recording_content(), at(), audit() (+3 more)

### Community 67 - "app/src/lib.rs"
Cohesion: 0.10
Nodes (22): FamilyMember, FamilyStatus, a_day_without_time_is_proposed_but_not_stored_as_a_due_date(), a_dictated_list_is_filed_after_confirmation_and_keeps_the_notes_source(), a_dictated_note_becomes_a_reminder_only_after_confirmation_and_survives_a_restart(), a_lost_identity_is_not_silently_replaced(), a_skipped_proposal_comes_back_one_interval_later(), a_torn_audit_line_stops_writes_and_changes_nothing() (+14 more)

### Community 68 - "body"
Cohesion: 0.12
Nodes (15): Args, main(), parse_args(), description, label, value, body, attributes (+7 more)

### Community 69 - "share/src/wire.rs"
Cohesion: 0.19
Nodes (12): a_member_reads_and_verifies_and_everyone_else_is_refused(), Body, Changes, Roster, Snapshot, MAX_PLAIN, Member, member() (+4 more)

### Community 70 - "places.dart"
Cohesion: 0.10
Nodes (18): _add, _askName, build, _busy, createState, fences, init, initState (+10 more)

### Community 71 - "invite.rs"
Cohesion: 0.14
Nodes (6): Join, Invite, JoinRequest, PREFIX, random_bytes(), random_secret()

### Community 72 - "Confidentiality"
Cohesion: 0.15
Nodes (8): ALL, Confidentiality, Circle, Public, Restricted, Secret, UnknownLabel, title()

### Community 73 - "query.rs"
Cohesion: 0.22
Nodes (10): Args, assertion_name(), clock(), format_locator(), load_area_names(), main(), parse_args(), Assertion (+2 more)

### Community 74 - "Workflow Events"
Cohesion: 0.13
Nodes (15): WorkflowEvent, ApprovalRequired, Approved, Compensated, Completed, ContextResolved, Denied, ExecutionStarted (+7 more)

### Community 75 - "Regìa roadmap"
Cohesion: 0.08
Nodes (36): ADR-012 Native clients versus cross-platform, Flutter + Rust core trial (apps/mobile), regia_call JSON-in JSON-out FFI (regia-mobile), CL-01 Client comparison, Device matrix (Windows, Android, iPhone+Mac, Arch), CL-01 reduced run (MVP-1, Flutter), allowBackup off, no sync in MVP-1, apps/mobile/scripts/build-apk.sh Android APK build (+28 more)

### Community 76 - "tests/backup.rs"
Cohesion: 0.33
Nodes (10): a_backup_restores_on_a_fresh_phone_and_the_same_code_keeps_working(), a_damaged_store_is_not_backed_up(), a_new_code_replaces_the_old_one_only_when_confirmed(), a_wrong_code_or_a_damaged_file_restores_nothing_and_writes_nothing(), kind(), no_backup_until_the_code_is_confirmed(), now(), phone_with_backup() (+2 more)

### Community 77 - "Request"
Cohesion: 0.06
Nodes (34): Request, AcceptSuggestion, AddItems, ApproveMember, Assign, BackupConfirm, BackupSaved, BackupSetup (+26 more)

### Community 78 - "Norm-1 Normalisation"
Cohesion: 0.24
Nodes (13): core(), EN_UNITS, everything_else_keeps_its_bytes(), IT_UNITS, normalise(), number(), pm_after(), spans() (+5 more)

### Community 79 - "background_test.dart"
Cohesion: 0.15
Nodes (7): call, Core, family, item, main, offline, ops

### Community 80 - "examples/backlog.rs"
Cohesion: 0.08
Nodes (13): main(), main(), MAX_RATIO, P95_MS, report(), loc(), main(), pct() (+5 more)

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
Cohesion: 0.09
Nodes (45): ActionDraft, ActionError, BlankValue, NoSource, AreaError, BlankReason, NoSource, NotProposed (+37 more)

### Community 87 - "AI-01 AI gateway, task router and runtime evaluation"
Cohesion: 0.09
Nodes (36): ADR template, ADR-001 Shared Rust core perimeter (proposed), ADR-006 Modular monolith, storage and backend API (proposed), ADR-007 State machine and outbox vs Temporal (proposed), WF-03 workflow state machine (core/domain/src/workflow.rs), Spike WFE-01 (increment 1 withdrawn), ADR-008 AI gateway and task router (proposed), Experiment AI-01 (R0 baseline 117/124, 0 dangerous) (+28 more)

### Community 88 - "ServiceOutcome"
Cohesion: 0.18
Nodes (6): ExternalSimulator, ServiceOutcome, DuplicateSuccess, Failure, Success, TimedOut

### Community 89 - "Replica"
Cohesion: 0.06
Nodes (20): CANARY, CLIENTS, SHARED, create(), main(), now_ms(), write_a(), Error (+12 more)

### Community 90 - "dat01/src/wire.rs"
Cohesion: 0.26
Nodes (12): Msg, Have, Ops, BINARY_TAG, compact_encoding_is_smaller_than_json(), decode(), empty_message_is_refused(), encode() (+4 more)

### Community 91 - "Experiment Issue Template"
Cohesion: 0.17
Nodes (11): label, placeholder, body, attributes, id, type, validations, description (+3 more)

### Community 92 - "Feature Request Template"
Cohesion: 0.17
Nodes (11): description, label, body, attributes, id, type, validations, description (+3 more)

### Community 93 - "BackupError"
Cohesion: 0.33
Nodes (6): BackupError, NotConfirmed, NotEmpty, NotSetUp, Unreadable, WrongCode

### Community 94 - "POL-01 Actions"
Cohesion: 0.11
Nodes (13): Action, .ALL, Create, Delete, Discover, Execute, Export, Read (+5 more)

### Community 95 - "tests/family.rs"
Cohesion: 0.09
Nodes (40): a_concurrent_change_is_resolved_by_relay_order_and_shown(), a_family_shares_the_list_and_assigned_reminders_and_nothing_else(), a_lost_answer_to_a_removal_does_not_block_the_family(), a_member_cannot_overwrite_what_was_never_shared_nor_sign_for_others(), a_member_who_leaves_and_joins_again_does_not_bring_back_what_was_bought(), a_new_phone_starts_from_the_snapshot_and_keeps_the_persons_reminders(), a_removed_member_gets_nothing_new_and_keeps_the_unsent_changes(), a_snapshot_does_not_invent_conflicts() (+32 more)

### Community 96 - "ADR Proposal Template"
Cohesion: 0.18
Nodes (10): label, body, attributes, id, type, validations, description, labels (+2 more)

### Community 97 - "report.rs"
Cohesion: 0.19
Nodes (7): at(), context(), main(), proposal(), setup_workflow(), OutboxRecord, WorkflowRunner

### Community 98 - "HT-12 — Mettere in funzione il relay della famiglia"
Cohesion: 0.20
Nodes (10): Comandi, Criteri di accettazione, Dove finisce il risultato, Evidenze da conservare, HT-12 — Mettere in funzione il relay della famiglia, Input e prerequisiti, Obiettivo, Perché serve una persona (+2 more)

### Community 99 - "CRY-01 results — reduced run for MVP-3 (2026-12-14)"
Cohesion: 0.20
Nodes (9): ADR-004 Key lifecycle, E2EE and MLS (proposed), Spike CRY-01 (group keys, planned), Cases, CRY-01 results — reduced run for MVP-3 (2026-12-14), Effect, Gate, Library facts, Metrics (+1 more)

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
Cohesion: 0.24
Nodes (12): ApprovalRequirement, NotRequired, Required, at(), context(), Ledger, proposal(), ready() (+4 more)

### Community 107 - "recovery.rs"
Cohesion: 0.17
Nodes (17): ShareError, Invalid, Network, NotApproved, Refused, Removed, Stale, a_mistyped_code_is_invalid_not_refused() (+9 more)

### Community 108 - "r3.rs"
Cohesion: 0.16
Nodes (6): agent(), content(), get(), NUM_CTX, NUM_PREDICT, Ollama

### Community 109 - "WorkflowState"
Cohesion: 0.12
Nodes (16): WorkflowState, ApprovalRequired, Approved, Compensated, Completed, ContextResolved, Denied, ExecutionStarted (+8 more)

### Community 110 - "Crate Manifests"
Cohesion: 0.31
Nodes (10): regia-app, regia-assist, regia-domain, regia-mobile, regia-relay, regia-share, regia-spike-ai01, regia-spike-dat01 (+2 more)

### Community 111 - "habit.rs"
Cohesion: 0.31
Nodes (12): a_regular_habit_is_proposed_one_interval_after_the_last_trip(), a_skip_moves_the_next_proposal_and_an_older_skip_does_not(), day(), Habit, MIN_TRIPS, next_due(), on(), RULES (+4 more)

### Community 112 - "due.rs"
Cohesion: 0.29
Nodes (10): dated(), Due, Ask, At, Day, Nothing, iso_date(), PIPELINE (+2 more)

### Community 113 - "family.dart"
Cohesion: 0.08
Nodes (19): _approve, _ask, build, _busy, _check, _create, createState, family (+11 more)

### Community 114 - "wfe01/tests/cases.rs"
Cohesion: 0.44
Nodes (10): at(), context(), proposal(), setup_workflow(), w01_crash_resume(), w02_timeout_outcome_unknown_reconciled(), w03_retry_keeps_one_effect(), w04_duplicate_delivery() (+2 more)

### Community 115 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 116 - "cry01/tests/cases.rs"
Cohesion: 0.23
Nodes (9): family(), k01_k02_every_member_reads_and_a_stranger_does_not(), k02_an_unknown_author_or_a_forged_body_is_refused(), k03_k07_a_new_device_reads_later_data_and_needs_a_snapshot_for_earlier_data(), k04_k08_k11_a_removed_member_gets_nothing_new_and_is_refused_but_keeps_copies(), k09_k10_a_key_backup_reads_old_copies_only_and_a_lost_device_rejoins_from_a_snapshot(), metrics_at_two_and_five_members(), RUNS (+1 more)

### Community 117 - "ai01/examples/run.rs"
Cohesion: 0.12
Nodes (21): R0, .ID, .VERSION, arg(), detail(), main(), pct(), tag() (+13 more)

### Community 118 - "SchemaError"
Cohesion: 0.23
Nodes (10): non_blank(), RawEnvelope, SchemaError, AreaSelfParent, Blank, EndsBeforeStart, ProposedAreaWithoutSource, SelfParent (+2 more)

### Community 119 - "setup.sh"
Cohesion: 0.53
Nodes (5): check(), fetch(), MSYS_NO_PATHCONV, setup.sh script, tree_sha()

### Community 120 - "ServerVisibility"
Cohesion: 0.19
Nodes (5): ServerVisibility, EndToEndEncrypted, ServerReadable, TransientWorker, UnknownVisibility

### Community 126 - "reminders.rs"
Cohesion: 0.33
Nodes (4): Args, main(), parse_args(), parse_now()

### Community 127 - "PolicyVersion"
Cohesion: 0.27
Nodes (3): BlankPolicyVersion, PolicyVersion, String

### Community 128 - "places_test.dart"
Cohesion: 0.12
Nodes (12): addPlace, enterText, FakePhone, main, names, pump, pumpAndSettle, pumpWidget (+4 more)

### Community 135 - "src/backup.rs"
Cohesion: 0.15
Nodes (13): App, BACKUP, BackupStatus, Bundle, FORMAT, read_text(), Setup, stage() (+5 more)

### Community 137 - "Value"
Cohesion: 0.24
Nodes (13): at(), captured(), fail(), Failure, family(), note(), notes(), read_backup() (+5 more)

### Community 138 - "rust/src/lib.rs"
Cohesion: 0.18
Nodes (9): APP, backup(), call(), error_json(), handle(), regia_call(), regia_free(), shopping() (+1 more)

### Community 140 - "tests/fingerprint.rs"
Cohesion: 0.48
Nodes (8): a_changed_payload_invalidates_the_derived_approval(), a_changed_policy_context_invalidates_the_derived_binding(), approval(), at(), context(), derived_hashes_drive_the_whole_approval_chain(), evaluate(), proposal()

### Community 142 - "voice_dates.rs"
Cohesion: 0.36
Nodes (3): now(), reminder_scripts_get_the_expected_instant(), scripts()

### Community 143 - "DateRole"
Cohesion: 0.40
Nodes (5): DateRole, Appointment, Due, Issued, Payment

### Community 144 - "processes.rs"
Cohesion: 0.13
Nodes (10): delays(), kill_after(), s07_a_killed_process_leaves_a_whole_store(), s07_b_killed_process_leaves_a_whole_store(), s07_kill(), s12_a_two_processes_lose_nothing(), s12_b_two_processes_lose_nothing(), s12_concurrent() (+2 more)

### Community 145 - "r4.rs"
Cohesion: 0.23
Nodes (3): add_tokens(), content(), Mistral

### Community 146 - "adapters.rs"
Cohesion: 0.18
Nodes (4): c02_truncated_output_creates_nothing(), c03_evidence_not_in_input_is_rejected(), OBJECTS, user_message_follows_the_frozen_template()

### Community 147 - "Op"
Cohesion: 0.20
Nodes (9): Op, Accept, Add, Bought, Cancel, Complete, Confirm, File (+1 more)

### Community 148 - "main"
Cohesion: 0.25
Nodes (9): arg(), main(), pct(), check_wav_format(), sha256_hex(), wav_duration_ms(), only_16_khz_mono_pcm16_is_accepted(), transcript_schema_is_strict_and_hashes_are_hex() (+1 more)

### Community 149 - "regia.dart"
Cohesion: 0.25
Nodes (6): day, _days, describe, l, _months, when

### Community 150 - "package:flutter/material.dart"
Cohesion: 0.29
Nodes (3): build, Onboarding, onDone

### Community 151 - "normalize"
Cohesion: 0.29
Nodes (7): normalize(), number_words(), word_errors(), normalisation_follows_the_frozen_rules(), spelled_numbers(), word_error_rate_counts_substitutions_deletions_insertions(), words()

### Community 153 - "Reversibility"
Cohesion: 0.50
Nodes (4): Reversibility, Cancellable, Compensable, Irreversible

## Knowledge Gaps
- **630 isolated node(s):** `regia`, `places`, `backupFiles`, `startError`, `showOnboarding` (+625 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1138 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Timestamp` connect `Timestamp` to `Slice and Fingerprint Tests`, `Act and Reminders Example`, `Audit Events`, `domain/src/lib.rs`, `tests/fingerprint.rs`, `Synthetic Store Verification`, `Gen`, `AppError`, `Workflow`, `App`, `slice_check.rs`, `Audit and Reminder Inspection`, `Reminder Records`, `jsonl.rs`, `Workflow Tests`, `Timestamp`, `src/family.rs`, `examples/capture.rs`, `extract.rs`, `Reminder Tests`, `Domain Slice Tests`, `app/src/lib.rs`, `share/src/wire.rs`, `report.rs`, `idempotency.rs`, `wfe01/tests/cases.rs`, `reminders.rs`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `Timestamp` (e.g. with `.assign()` and `.share()`) actually correct?**
  _`Timestamp` has 11 INFERRED edges - model-reasoned connections that need verification._
- **What connects `regia`, `places`, `backupFiles` to the rest of the system?**
  _630 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `relay/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07515734912995187 - nodes in this community are weakly interconnected._
- **Why does `Regìa roadmap` connect `Regìa roadmap` to `Technical Report Vision`, `CRY-01 results — reduced run for MVP-3 (2026-12-14)`, `Project Principles and Contributing`, `Collaborator Handbook and Tasks`, `AI-01 AI gateway, task router and runtime evaluation`, `Risk register`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **Should `Act and Reminders Example` be split into smaller, more focused modules?**
  _Cohesion score 0.13825757575757575 - nodes in this community are weakly interconnected._
- **Why does `Collaborator handbook` connect `Collaborator Handbook and Tasks` to `POL-01 Results`, `Project Principles and Contributing`, `Regìa roadmap`, `Install Regia on Android (tester guide)`, `AI-01 AI gateway, task router and runtime evaluation`?**
  _High betweenness centrality (0.056) - this node is a cross-community bridge._