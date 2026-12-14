# Graph Report - regia  (2026-12-14)

## Corpus Check
- 239 files · ~152,171 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 58 file(s) not represented in the graph (top: (none) 14, .xml 8, .jsonl 8)

## Summary
- 2591 nodes · 6378 edges · 126 communities (108 shown, 18 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 336 edges (avg confidence: 0.85)
- Token cost: 414,020 input · 0 output

## Graph Freshness
- Built from commit: `2014c6b6`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Slice and Fingerprint Tests
- Timestamp
- Act and Reminders Example
- Mobile FFI Dart Bindings
- alt_a.rs
- DAT-01 Alt B Op Log
- DAT-01 Alt C
- Flutter App UI
- Provenance and Sources
- Audit Events
- R0 Deterministic Rules
- envelope.rs
- DAT-01 Membership and Migration
- DAT-01 Sync Scenarios
- Collaborator Handbook and Tasks
- Synthetic Store Verification
- Experiment card template
- Synthetic Data Generator
- Experiment Cards
- rust/src/lib.rs
- DAT-01 Replica and Backlog
- POL-01 Rego Oracle
- AI-01 Router
- app/src/lib.rs
- slice_check.rs
- Assist Task Contract
- Synthetic Task Generation
- DAT-01 Simulator
- bench.rs
- cry01/src/lib.rs
- Audit and Reminder Inspection
- Reminder Records
- Workflow Proposals and Approval
- Technical Report Vision
- Scorecard Workflow
- AI-01 Routing Tests
- Cedar Engine
- Flutter Pubspec
- jsonl.rs
- VOX-01 Transcript Parsing
- POL-01 Case Tests
- domain/src/lib.rs
- Project Principles and Contributing
- Mobile Reminders Notifications
- Workflow Tests
- iOS Runner
- DAT-01 Process Kill Tests
- VOX-01 Runner and Scoring
- review.rs
- Roadmap and Gates
- AI-01 Scoring
- reminders.rs
- Shopping List Proposals
- Read View Decisions
- AI-01 R3 Ollama Adapter
- POL-01 Latency and Requests
- AI-01 LLM Client
- examples/capture.rs
- examples/verify.rs
- Confidentiality
- Risk register
- extract.rs
- Flutter Flow Tests
- Workflow States
- POL-01 Oracle Tests
- Reminder Tests
- Domain Slice Tests
- Task
- body
- PolicyVersion
- DAT-01 Writer Binary
- Due Date Proposal
- Habit Proposals
- Query Example
- Workflow Events
- Idempotency Tests
- WFE-01 External Simulator
- Request
- Norm-1 Normalisation
- AI-01 Run Example
- wire.rs
- Dependabot Config
- Human Task Issue Template
- PR Title Workflow
- AI-01 Adapter Contract
- Woodpecker CI Pipeline
- Object
- ADR-009 and VOX-01 Results
- run
- Server Visibility
- ServerVisibility
- Experiment Issue Template
- Feature Request Template
- VOX-01 Audio Scripts
- POL-01 Actions
- fs
- ADR Proposal Template
- AI-01 Adapter Tests
- AI-01 R4 Mistral Adapter
- SourceKind
- Dependency Review Workflow
- regia-spike-cry01
- DAT-01 Increment 4 Tests
- POL-01 Results
- Markdownlint Config
- AI-01 Golden Tests
- VOX-01 WAV Utilities
- Voice Date Tests
- Crate Manifests
- normalize
- HomePage
- contact_links
- in-docker.sh
- MainActivity.kt
- build-apk.sh
- build-rust-android.sh
- make-keystore.sh
- Onboarding
- RegiaError
- regia-spike-vox01

## God Nodes (most connected - your core abstractions)
1. `Timestamp` - 107 edges
2. `Circle` - 84 edges
3. `Device` - 56 edges
4. `Workflow` - 51 edges
5. `Task` - 49 edges
6. `AltB` - 46 edges
7. `Confidentiality` - 43 edges
8. `Object` - 42 edges
9. `AltA` - 41 edges
10. `AppError` - 39 edges

## Surprising Connections (you probably didn't know these)
- `ADR-009 AI providers and runtimes (proposed)` --references--> `regia-assist crate (norm-1, R0, due-date proposal)`  [INFERRED]
  docs/adr/009-ai-providers-runtimes.md → README.md
- `run()` --references--> `Timestamp`  [INFERRED]
  spikes/ai01/examples/extract.rs → core/domain/src/entity.rs
- `run()` --calls--> `confirm_due()`  [INFERRED]
  spikes/ai01/examples/extract.rs → core/domain/src/capture.rs
- `covers_every_label_visibility_kind_and_date_role()` --calls--> `field()`  [INFERRED]
  core/domain/src/synthetic.rs → spikes/dat01/tests/migration.rs
- `score()` --calls--> `fail()`  [INFERRED]
  spikes/ai01/src/score.rs → apps/mobile/rust/src/lib.rs

## Import Cycles
- 1-file cycle: `spikes/ai01/tests/common/mod.rs -> spikes/ai01/tests/common/mod.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/reminder.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/view.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/visibility.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/fingerprint.rs -> core/domain/src/lib.rs -> core/domain/src/fingerprint.rs`
- 2-file cycle: `core/domain/src/envelope.rs -> core/domain/src/lib.rs -> core/domain/src/envelope.rs`
- 2-file cycle: `core/domain/src/audit.rs -> core/domain/src/lib.rs -> core/domain/src/audit.rs`
- 2-file cycle: `core/domain/src/label.rs -> core/domain/src/lib.rs -> core/domain/src/label.rs`
- 2-file cycle: `core/domain/src/id.rs -> core/domain/src/lib.rs -> core/domain/src/id.rs`
- 3-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs`
- 3-file cycle: `core/domain/src/label.rs -> core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/label.rs`
- 3-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/visibility.rs -> core/domain/src/lib.rs`
- 3-file cycle: `core/domain/src/entity.rs -> core/domain/src/object.rs -> core/domain/src/lib.rs -> core/domain/src/entity.rs`
- 3-file cycle: `core/domain/src/lib.rs -> core/domain/src/view.rs -> core/domain/src/object.rs -> core/domain/src/lib.rs`
- 3-file cycle: `core/domain/src/envelope.rs -> core/domain/src/object.rs -> core/domain/src/lib.rs -> core/domain/src/envelope.rs`
- 3-file cycle: `core/domain/src/entity.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs -> core/domain/src/entity.rs`
- 3-file cycle: `core/domain/src/lib.rs -> core/domain/src/workflow.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs`
- 3-file cycle: `core/domain/src/lib.rs -> core/domain/src/view.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs`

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

## Communities (126 total, 18 thin omitted)

### Community 0 - "Slice and Fingerprint Tests"
Cohesion: 0.12
Nodes (29): ActionDraft, ActionError, BlankValue, NoSource, propose_action_for_task(), CONTEXT_DOMAIN, context_fingerprint_is_deterministic_and_binding(), digest() (+21 more)

### Community 1 - "Timestamp"
Cohesion: 0.14
Nodes (25): build_task(), canary_markers_are_refused_and_ordinary_words_are_not(), capture_text_with_source(), capture_voice_in_circle(), CaptureError, BlankText, CanaryInput, EmptySpan (+17 more)

### Community 2 - "Act and Reminders Example"
Cohesion: 0.13
Nodes (25): Args, ask_approval(), DEFAULT_POLICY_HASH, DEFAULT_PROPOSAL_HASH, DEMO_APPROVER, DEMO_PRINCIPAL, drive(), due_hint() (+17 more)

### Community 3 - "Mobile FFI Dart Bindings"
Cohesion: 0.04
Nodes (51): acceptSuggestion, addItems, at, bought, _CallC, cancel, capture, Captured (+43 more)

### Community 4 - "alt_a.rs"
Cohesion: 0.07
Nodes (30): actor(), changed_objs(), cuts_of(), decode(), derive(), derive_vis(), Derived, device_of() (+22 more)

### Community 5 - "DAT-01 Alt B Op Log"
Cohesion: 0.11
Nodes (20): AltB, Batch, BSync, covered(), Cuts, cuts_on(), db(), derive() (+12 more)

### Community 6 - "DAT-01 Alt C"
Cohesion: 0.09
Nodes (11): AltA, ASync, AltC, CSync, frame_roundtrip_all_shapes(), Halves, on_a(), pack() (+3 more)

### Community 7 - "Flutter App UI"
Cohesion: 0.04
Nodes (40): _accept, _actions, _addItems, _bought, build, _capture, _confirm, createState (+32 more)

### Community 8 - "Provenance and Sources"
Cohesion: 0.09
Nodes (18): BlankReason, Confidence, ConfidenceOutOfRange, fact_json_roundtrip(), Locator, CharSpan, Page, TimeSpan (+10 more)

### Community 9 - "Audit Events"
Cohesion: 0.13
Nodes (20): allow_without_approver_is_unrepresentable(), AuditDecision, Allow, Deny, AuditEvent, AuditEventWire, AuditRecord, AuditResult (+12 more)

### Community 10 - "R0 Deterministic Rules"
Cohesion: 0.12
Nodes (37): amount(), clarify(), clause(), clauses(), clean_title(), clock(), dated(), digits() (+29 more)

### Community 11 - "envelope.rs"
Cohesion: 0.15
Nodes (20): AreaFile, Area, Circle, DatedValue, Document, Event, Membership, Person (+12 more)

### Community 12 - "DAT-01 Membership and Migration"
Cohesion: 0.10
Nodes (38): Reason, Dependent, MovedAway, Revoked, Sim, create(), dependent_setup(), for_both! (+30 more)

### Community 13 - "DAT-01 Sync Scenarios"
Cohesion: 0.07
Nodes (33): Dataset, Item, Act, act(), Create, Delete, Offline, Online (+25 more)

### Community 14 - "Collaborator Handbook and Tasks"
Cohesion: 0.08
Nodes (38): CI gate (.woodpecker/ci.yml, ci-local), Code of Conduct (Contributor Covenant 2.1), Contributing guide, Definition of Done (report 9.2), Signed and signed-off commits (DCO), G3 pilot checklist (draft), Real data in G3: owner decision pending, Agent prepares, person executes, owner decides (+30 more)

### Community 15 - "Synthetic Store Verification"
Cohesion: 0.23
Nodes (28): append_line(), a_reminder_follows_the_latest_decision_of_its_action(), a_reminder_must_match_one_completed_action(), a_succeeded_action_without_a_reminder_is_valid(), a_visible_reminder_must_match_circle_and_owner(), absent_optional_stores_are_skipped_not_failed(), allow_without_approver_is_a_refused_line(), an_invalid_reminder_window_is_rejected() (+20 more)

### Community 16 - "Experiment card template"
Cohesion: 0.07
Nodes (43): ADR template, ADR-001 Shared Rust core perimeter (proposed), ADR-004 Key lifecycle, E2EE and MLS (proposed), Spike CRY-01 (group keys, planned), ADR-006 Modular monolith, storage and backend API (proposed), ADR-007 State machine and outbox vs Temporal (proposed), WF-03 workflow state machine (core/domain/src/workflow.rs), Spike WFE-01 (increment 1 withdrawn) (+35 more)

### Community 17 - "Synthetic Data Generator"
Cohesion: 0.12
Nodes (25): BASE_MS, BASE_SECS, canary_marks_exactly_restricted_and_secret_and_they_are_never_server_readable(), cardinalities_match_the_declared_profile(), collect_sources(), covers_every_label_visibility_kind_and_date_role(), DAY, depth() (+17 more)

### Community 18 - "Experiment Cards"
Cohesion: 0.14
Nodes (20): ADR-002 Data model and source of truth (proposed), Benchmark DAT-01 (data model and sync), S-08 byte criterion (reported metric, not a gate), ADR-003 Sync engine and conflict semantics (proposed), K-08 Revocation while a device is offline, DAT-01 increment 3 raw bench and S-08 output, DAT-01 increment 4 raw bench and S-08 output, DAT-01 increment 1 raw bench output (+12 more)

### Community 19 - "rust/src/lib.rs"
Cohesion: 0.15
Nodes (8): APP, call(), error_json(), handle(), regia_call(), regia_free(), shopping(), the_json_call_drives_capture_confirmation_and_reminders()

### Community 20 - "DAT-01 Replica and Backlog"
Cohesion: 0.08
Nodes (7): small_dataset_loads_and_has_canaries_and_partial_membership(), Error, Replica, Schema, V0, V1, MAX_ROUNDS

### Community 21 - "POL-01 Rego Oracle"
Cohesion: 0.14
Nodes (9): Decision, Engine, engines(), Request, is_view(), Oracle, input(), POLICY (+1 more)

### Community 22 - "AI-01 Router"
Cohesion: 0.12
Nodes (14): AuditRecord, Candidate, Gateway, Meta, Refusal, CanaryForbidsCloud, LabelForbidsCloud, NeedsConsent (+6 more)

### Community 23 - "app/src/lib.rs"
Cohesion: 0.07
Nodes (58): a_day_without_time_is_proposed_but_not_stored_as_a_due_date(), a_dictated_list_is_filed_after_confirmation_and_keeps_the_notes_source(), a_dictated_note_becomes_a_reminder_only_after_confirmation_and_survives_a_restart(), a_habit_is_proposed_when_due_accepted_with_its_evidence_and_survives_a_restart(), a_lost_identity_is_not_silently_replaced(), a_skipped_proposal_comes_back_one_interval_later(), a_torn_audit_line_stops_writes_and_changes_nothing(), an_unreadable_line_stops_every_write_and_is_kept() (+50 more)

### Community 24 - "slice_check.rs"
Cohesion: 0.34
Nodes (15): act_approved(), act_default_deny(), act_withheld_approval(), at(), capture_and_review(), cited_query(), evaluate_to_policy(), fill_store() (+7 more)

### Community 25 - "Assist Task Contract"
Cohesion: 0.13
Nodes (21): CONTRACT_VERSION, Dated, Obj, ObjKind, Document, Event, Note, Task (+13 more)

### Community 26 - "Synthetic Task Generation"
Cohesion: 0.23
Nodes (11): CircleInfo, document(), event(), Gen, generate(), memberships(), people(), persons() (+3 more)

### Community 28 - "bench.rs"
Cohesion: 0.07
Nodes (18): Args, main(), parse_args(), main(), main(), MAX_RATIO, P95_MS, report() (+10 more)

### Community 29 - "cry01/src/lib.rs"
Cohesion: 0.06
Nodes (25): Cases, CRY-01 results — reduced run for MVP-3 (2026-12-14), Effect, Gate, Library facts, Metrics, Setup, Device (+17 more)

### Community 30 - "Audit and Reminder Inspection"
Cohesion: 0.21
Nodes (19): approver_label(), at(), audit(), audit_view_counts_refused(), audit_view_filters_by_circle_and_orders(), audit_view_rejects_forbidden_without_echoing_it(), AuditView, decision_label() (+11 more)

### Community 31 - "Reminder Records"
Cohesion: 0.19
Nodes (13): circle_invariants(), at(), identity_is_the_action_identity(), invalid_window_is_unrepresentable(), InvalidReminderWindow, json_roundtrip(), only_a_completed_allowed_action_is_due(), record() (+5 more)

### Community 32 - "Workflow Proposals and Approval"
Cohesion: 0.13
Nodes (17): ActionProposal, Approval, InconsistentWorkflow, opaque_string!, TransitionContext, TransitionError, ApprovalMissing, ApprovalOutsideWindow (+9 more)

### Community 33 - "Technical Report Vision"
Cohesion: 0.08
Nodes (32): Experimental release checklist, Non-negotiable gates before multi-person real data (§8.2), AR-02 Real local-first, AR-03 Deterministic convergence, AR-07 Governed agent, AR-09 Replaceable AI providers, R-01 CRDT + SQL + E2EE complexity unsustainable, DAT-01 storage and sync experiment (+24 more)

### Community 34 - "Scorecard Workflow"
Cohesion: 0.08
Nodes (23): permissions, runs-on, steps, jobs, analysis, name, on, branch_protection_rule (+15 more)

### Community 35 - "AI-01 Routing Tests"
Cohesion: 0.21
Nodes (14): Fake, nothing(), req(), cloud(), cloud_runs_only_with_consent(), local_failing(), r01_secret_with_only_cloud_stops(), r02_restricted_never_falls_back_to_cloud() (+6 more)

### Community 36 - "Cedar Engine"
Cohesion: 0.12
Nodes (6): CedarEngine, group(), Groups, POLICIES, SCHEMA, uid()

### Community 37 - "Flutter Pubspec"
Cohesion: 0.09
Nodes (21): dependencies, ffi, flutter, flutter_local_notifications, flutter_localizations, path_provider, timezone, description (+13 more)

### Community 38 - "jsonl.rs"
Cohesion: 0.18
Nodes (16): a_missing_store_is_an_error(), append_line_creates_the_store_and_preserves_existing_lines(), ContentFreeRead, crlf_terminators_are_parsed_and_preserved_for_rewrites(), FORBIDDEN_TOKENS, JsonlReport, parse_line(), path() (+8 more)

### Community 39 - "VOX-01 Transcript Parsing"
Cohesion: 0.15
Nodes (18): EN_TENS, EN_UNITS, IT_TENS, IT_UNITS, ms(), parse_vosk_lines(), parse_whisper_json(), Segment (+10 more)

### Community 40 - "POL-01 Case Tests"
Cohesion: 0.36
Nodes (14): check(), p01_member_reads_own_circle(), p02_sibling_and_parent_are_denied(), p03_nested_circles_parent_owner_descends_view_only(), p04_restricted_and_secret_only_named(), p05_discover_is_separate_from_read_and_does_not_leak(), p06_missing_unknown_or_invalid_is_deny(), p07_untrusted_mutation_needs_approval() (+6 more)

### Community 41 - "domain/src/lib.rs"
Cohesion: 0.09
Nodes (27): ApprovalRequirement, NotRequired, Required, Payload, Reversibility, Cancellable, Compensable, Irreversible (+19 more)

### Community 42 - "Project Principles and Contributing"
Cohesion: 0.15
Nodes (14): AGENTS.md agent instructions, iOS launch screen assets, regia_call C ABI (regia-mobile crate), Regia mobile app (MVP-1 and MVP-2), Release APK signing key kept outside repository, Shopping lists and purchase-habit proposals, CLAUDE.md (includes AGENTS.md), Experiment CL-01 (mobile client and bindings) (+6 more)

### Community 43 - "Mobile Reminders Notifications"
Cohesion: 0.10
Nodes (14): _android, _askedExact, askExact, at, _details, init, _last, Nudge (+6 more)

### Community 44 - "Workflow Tests"
Cohesion: 0.33
Nodes (17): a_refused_approval_ends_denied(), approval_for(), at(), context(), deserialisation_cannot_forge_an_approved_workflow(), evaluate(), execution_revalidates_expiry_proposal_binding_and_policy_context(), first_evaluation_binds_the_proposal_context() (+9 more)

### Community 45 - "iOS Runner"
Cohesion: 0.11
Nodes (6): AppDelegate, SceneDelegate, RunnerTests, Flutter, UIKit, XCTest

### Community 46 - "DAT-01 Process Kill Tests"
Cohesion: 0.16
Nodes (12): delays(), kill_after(), reopen(), resync(), s07_a_killed_process_leaves_a_whole_store(), s07_b_killed_process_leaves_a_whole_store(), s07_kill(), s12_a_two_processes_lose_nothing() (+4 more)

### Community 47 - "VOX-01 Runner and Scoring"
Cohesion: 0.16
Nodes (5): CPUS, docker(), mem_mib(), MEMORY, Run

### Community 48 - "review.rs"
Cohesion: 0.16
Nodes (15): Args, ask_confirmation(), LineOutcome, Confirmed, NoProposal, NotApplicable, Refused, Skipped (+7 more)

### Community 49 - "Roadmap and Gates"
Cohesion: 0.12
Nodes (25): allowBackup off, no sync in MVP-1, apps/mobile/scripts/build-apk.sh Android APK build, CL-01 reduced run (ADR-012 trial evidence), HT-10 Regìa on the phone for 14 days, Confirmed reminder is a fixed instant in phone timezone, Anonymous tester questionnaire (numbers only), Purchase habit proposal (needs at least three purchases), HT-11 Regìa tried by other people for 14 days (+17 more)

### Community 50 - "AI-01 Scoring"
Cohesion: 0.14
Nodes (18): DateRole, Appointment, Due, Issued, Payment, Expect, Golden, TaskResult (+10 more)

### Community 51 - "reminders.rs"
Cohesion: 0.29
Nodes (5): Args, main(), parse_args(), parse_now(), value

### Community 52 - "Shopping List Proposals"
Cohesion: 0.20
Nodes (18): a_dictated_list_is_split_on_commas_and_conjunctions(), bare(), CUES, DATE_WORDS, date_words_are_left_out_of_items(), duplicates_are_dropped_by_key(), item_key(), Items (+10 more)

### Community 53 - "Read View Decisions"
Cohesion: 0.22
Nodes (11): other_circles_are_withheld_but_public_and_circle_are_shown(), ReadDecision, Show, Withheld, ReadView, restricted_and_secret_with_canary_are_withheld_even_in_an_allowed_circle(), task(), visible_output_never_contains_a_canary_from_a_withheld_object() (+3 more)

### Community 54 - "AI-01 R3 Ollama Adapter"
Cohesion: 0.15
Nodes (7): add_tokens(), agent(), content(), get(), NUM_CTX, NUM_PREDICT, Ollama

### Community 55 - "POL-01 Latency and Requests"
Cohesion: 0.15
Nodes (14): Role, Guest, Member, Owner, main(), workload(), Context, EXCLUDED_CATEGORIES (+6 more)

### Community 56 - "AI-01 LLM Client"
Cohesion: 0.17
Nodes (10): extract_system_prompt(), messages(), parse(), PROMPT_DOC, PROMPT_VERSION, system_prompt(), TOKENS_IN, TOKENS_OUT (+2 more)

### Community 57 - "examples/capture.rs"
Cohesion: 0.19
Nodes (10): Args, join_segments(), main(), parse_args(), read_text(), read_voice(), seg(), Segment (+2 more)

### Community 58 - "examples/verify.rs"
Cohesion: 0.39
Nodes (3): Args, main(), parse_args()

### Community 59 - "Confidentiality"
Cohesion: 0.13
Nodes (14): Confidentiality, Circle, Public, Restricted, Secret, every_field_is_required(), header(), json_roundtrip() (+6 more)

### Community 60 - "Risk register"
Cohesion: 0.05
Nodes (52): AR-01 Explicit domains and contracts, AR-04 Circle boundaries enforced everywhere, AR-05 Encryption consistent with threat model, AR-06 Knowledge provenance, AR-08 Resumable workflows, AR-10 Explicit degradation, AR-11 Data portability, AR-12 Observability without exfiltration (+44 more)

### Community 61 - "extract.rs"
Cohesion: 0.19
Nodes (8): Args, ask(), main(), parse_args(), parse_offset(), review(), rfc3339(), run()

### Community 62 - "Flutter Flow Tests"
Cohesion: 0.12
Nodes (9): call, FakeCore, _item, main, notes, now, shop, skipped (+1 more)

### Community 63 - "Workflow States"
Cohesion: 0.12
Nodes (16): WorkflowState, ApprovalRequired, Approved, Compensated, Completed, ContextResolved, Denied, ExecutionStarted (+8 more)

### Community 64 - "POL-01 Oracle Tests"
Cohesion: 0.19
Nodes (5): ancestors(), Ids, ids(), request(), role()

### Community 65 - "Reminder Tests"
Cohesion: 0.35
Nodes (11): should_remind(), approve_and_complete(), at(), completed_allowed_action_gets_a_content_free_reminder(), ctx(), denied_action_never_schedules_a_reminder(), evaluate(), failed_execution_never_schedules_a_reminder() (+3 more)

### Community 66 - "Domain Slice Tests"
Cohesion: 0.44
Nodes (7): approval_from_another_circle_is_refused_leaving_the_state_unchanged(), approved_slice_records_an_allow_without_recording_content(), at(), audit(), denied_slice_never_executes_and_records_a_deny(), evaluate(), setup()

### Community 67 - "Task"
Cohesion: 0.15
Nodes (20): AreaError, BlankReason, NoSource, NotProposed, confirm_area(), confirm_due(), confirm_proposed(), DueError (+12 more)

### Community 68 - "body"
Cohesion: 0.17
Nodes (11): description, label, body, attributes, id, type, validations, description (+3 more)

### Community 69 - "PolicyVersion"
Cohesion: 0.27
Nodes (3): BlankPolicyVersion, PolicyVersion, String

### Community 70 - "DAT-01 Writer Binary"
Cohesion: 0.17
Nodes (11): create(), main(), now_ms(), write_a(), Op, Create, Delete, Move (+3 more)

### Community 71 - "Due Date Proposal"
Cohesion: 0.25
Nodes (11): dated(), Due, Ask, At, Day, Nothing, hh_mm(), iso_date() (+3 more)

### Community 72 - "Habit Proposals"
Cohesion: 0.31
Nodes (12): a_regular_habit_is_proposed_one_interval_after_the_last_trip(), a_skip_moves_the_next_proposal_and_an_older_skip_does_not(), day(), Habit, MIN_TRIPS, next_due(), on(), RULES (+4 more)

### Community 73 - "Query Example"
Cohesion: 0.22
Nodes (10): Args, assertion_name(), clock(), format_locator(), load_area_names(), main(), parse_args(), Assertion (+2 more)

### Community 74 - "Workflow Events"
Cohesion: 0.13
Nodes (15): WorkflowEvent, ApprovalRequired, Approved, Compensated, Completed, ContextResolved, Denied, ExecutionStarted (+7 more)

### Community 75 - "Idempotency Tests"
Cohesion: 0.32
Nodes (9): at(), context(), Ledger, proposal(), ready(), repeated_approval_and_completion_events_are_refused(), Setup, w03_retry_after_reconciliation_keeps_one_effect() (+1 more)

### Community 76 - "WFE-01 External Simulator"
Cohesion: 0.14
Nodes (8): ExternalSimulator, OutboxRecord, ServiceOutcome, DuplicateSuccess, Failure, Success, TimedOut, WorkflowRunner

### Community 77 - "Request"
Cohesion: 0.12
Nodes (17): Request, AcceptSuggestion, AddItems, Bought, Cancel, Capture, Complete, Confirm (+9 more)

### Community 78 - "Norm-1 Normalisation"
Cohesion: 0.24
Nodes (13): core(), EN_UNITS, everything_else_keeps_its_bytes(), IT_UNITS, normalise(), number(), pm_after(), spans() (+5 more)

### Community 79 - "AI-01 Run Example"
Cohesion: 0.26
Nodes (9): arg(), detail(), main(), pct(), tag(), Verdict, Dangerous, Fail (+1 more)

### Community 80 - "wire.rs"
Cohesion: 0.25
Nodes (12): Msg, Have, Ops, BINARY_TAG, compact_encoding_is_smaller_than_json(), decode(), empty_message_is_refused(), encode() (+4 more)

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

### Community 86 - "Object"
Cohesion: 0.11
Nodes (20): Envelope, non_blank(), Object, Area, Circle, Document, Event, Membership (+12 more)

### Community 87 - "ADR-009 and VOX-01 Results"
Cohesion: 0.18
Nodes (16): Experiment AI-01 (R0 baseline 117/124, 0 dangerous), ADR-009 AI providers and runtimes (proposed), Experiment VOX-01 (speech-to-text), Vosk small STT, VOX-01 increment 1 results, whisper.cpp base and small STT, VOX-01 gate: network, stability, canary, speed, Synthetic Piper TTS test set (clean and noisy) (+8 more)

### Community 88 - "run"
Cohesion: 0.31
Nodes (9): at(), captured(), fail(), Failure, note(), notes(), rfc(), run() (+1 more)

### Community 89 - "Server Visibility"
Cohesion: 0.09
Nodes (7): IdError, Malformed, WrongVersion, typed_id!, ALL, UnknownLabel, UnknownVisibility

### Community 90 - "ServerVisibility"
Cohesion: 0.29
Nodes (4): ServerVisibility, EndToEndEncrypted, ServerReadable, TransientWorker

### Community 91 - "Experiment Issue Template"
Cohesion: 0.17
Nodes (11): label, placeholder, body, attributes, id, type, validations, description (+3 more)

### Community 92 - "Feature Request Template"
Cohesion: 0.17
Nodes (11): description, label, body, attributes, id, type, validations, description (+3 more)

### Community 94 - "POL-01 Actions"
Cohesion: 0.17
Nodes (10): Action, .ALL, Create, Delete, Discover, Execute, Export, Read (+2 more)

### Community 95 - "fs"
Cohesion: 0.32
Nodes (4): files(), invalid_fixtures_are_refused_for_the_stated_reason(), REFUSED, valid_fixtures_roundtrip_exactly()

### Community 96 - "ADR Proposal Template"
Cohesion: 0.18
Nodes (10): label, body, attributes, id, type, validations, description, labels (+2 more)

### Community 97 - "AI-01 Adapter Tests"
Cohesion: 0.18
Nodes (4): c02_truncated_output_creates_nothing(), c03_evidence_not_in_input_is_rejected(), OBJECTS, user_message_follows_the_frozen_template()

### Community 99 - "SourceKind"
Cohesion: 0.33
Nodes (6): SourceKind, Email, Image, Pdf, Text, Voice

### Community 100 - "Dependency Review Workflow"
Cohesion: 0.20
Nodes (9): jobs, review, name, on, permissions, contents, runs-on, steps (+1 more)

### Community 102 - "DAT-01 Increment 4 Tests"
Cohesion: 0.25
Nodes (8): S-08 small backlog tests, DAT-01 increment 4 test run, Hybrid logical clock ordering and device tie-break, S-09/S-10 membership revocation and circle move tests (alt A, B, C), S-06 schema migration tests (alt A, B, C), S-07/S-12 killed and concurrent process tests, S-01..S-05, S-11 offline sync and conflict tests, Compact wire encoding with JSON oracle roundtrip

### Community 103 - "POL-01 Results"
Cohesion: 0.39
Nodes (5): POL-01 raw latency output, Cedar policy engine (cedar-policy 4.14.1), Hand-written policy oracle (differential fixture), POL-01 results, Rego via regorus 0.15.0

### Community 105 - "Markdownlint Config"
Cohesion: 0.20
Nodes (9): config, default, MD013, MD024, MD033, MD041, MD060, ignores (+1 more)

### Community 106 - "AI-01 Golden Tests"
Cohesion: 0.27
Nodes (11): R0, .ID, .VERSION, golden(), c01_r0_always_returns_a_valid_result(), c02_c03_bad_output_is_rejected(), c04_swapped_adapter_same_contract(), gateway() (+3 more)

### Community 107 - "VOX-01 WAV Utilities"
Cohesion: 0.25
Nodes (9): arg(), main(), pct(), check_wav_format(), sha256_hex(), wav_duration_ms(), only_16_khz_mono_pcm16_is_accepted(), transcript_schema_is_strict_and_hashes_are_hex() (+1 more)

### Community 108 - "Voice Date Tests"
Cohesion: 0.36
Nodes (3): now(), reminder_scripts_get_the_expected_instant(), scripts()

### Community 110 - "Crate Manifests"
Cohesion: 0.36
Nodes (8): regia-app, regia-assist, regia-domain, regia-mobile, regia-spike-ai01, regia-spike-dat01, regia-spike-pol01, regia-spike-wfe01

### Community 112 - "normalize"
Cohesion: 0.29
Nodes (7): normalize(), number_words(), word_errors(), normalisation_follows_the_frozen_rules(), spelled_numbers(), word_error_rate_counts_substitutions_deletions_insertions(), words()

### Community 113 - "HomePage"
Cohesion: 0.33
Nodes (4): HomePage, _HomePageState, RegiaApp, _RegiaAppState

### Community 115 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 116 - "in-docker.sh"
Cohesion: 0.67
Nodes (5): in_container(), MSYS_NO_PATHCONV, runner(), in-docker.sh script, sync_inputs()

## Knowledge Gaps
- **383 isolated node(s):** `regia-spike-cry01`, `Blank`, `Serialise`, `BlankValue`, `NoSource` (+378 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 813 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Timestamp` connect `Timestamp` to `Slice and Fingerprint Tests`, `Act and Reminders Example`, `Audit Events`, `envelope.rs`, `Synthetic Store Verification`, `Synthetic Data Generator`, `app/src/lib.rs`, `slice_check.rs`, `Synthetic Task Generation`, `Audit and Reminder Inspection`, `Reminder Records`, `Workflow Proposals and Approval`, `jsonl.rs`, `domain/src/lib.rs`, `Workflow Tests`, `reminders.rs`, `examples/capture.rs`, `extract.rs`, `Reminder Tests`, `Domain Slice Tests`, `Task`, `Idempotency Tests`?**
  _High betweenness centrality (0.060) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `Timestamp` (e.g. with `.add_items()` and `.audit_line()`) actually correct?**
  _`Timestamp` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `regia-spike-cry01`, `Blank`, `Serialise` to the rest of the system?**
  _383 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Slice and Fingerprint Tests` be split into smaller, more focused modules?**
  _Cohesion score 0.12280701754385964 - nodes in this community are weakly interconnected._
- **Why does `Confidentiality` connect `Confidentiality` to `AI-01 Adapter Tests`, `AI-01 Routing Tests`, `Due Date Proposal`, `domain/src/lib.rs`, `AI-01 Golden Tests`, `envelope.rs`, `DAT-01 Sync Scenarios`, `Synthetic Store Verification`, `Synthetic Data Generator`, `AI-01 Scoring`, `Read View Decisions`, `AI-01 Router`, `POL-01 Rego Oracle`, `slice_check.rs`, `Server Visibility`, `Synthetic Task Generation`, `bench.rs`, `Assist Task Contract`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **Should `Timestamp` be split into smaller, more focused modules?**
  _Cohesion score 0.1402116402116402 - nodes in this community are weakly interconnected._
- **Why does `Regìa roadmap` connect `Roadmap and Gates` to `Technical Report Vision`, `Project Principles and Contributing`, `Collaborator Handbook and Tasks`, `Experiment card template`, `Risk register`, `cry01/src/lib.rs`?**
  _High betweenness centrality (0.048) - this node is a cross-community bridge._