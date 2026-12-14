# Graph Report - regia  (2026-12-14)

## Corpus Check
- 251 files · ~162,408 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 61 file(s) not represented in the graph (top: (none) 15, .xml 8, .jsonl 8)

## Summary
- 2861 nodes · 7307 edges · 123 communities (106 shown, 17 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 379 edges (avg confidence: 0.85)
- Token cost: 414,020 input · 0 output

## Graph Freshness
- Built from commit: `9a204368`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Slice and Fingerprint Tests
- relay/src/lib.rs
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
- Timestamp
- Experiment Cards
- AppError
- DAT-01 Replica and Backlog
- POL-01 Rego Oracle
- AI-01 Router
- App
- slice_check.rs
- Assist Task Contract
- Synthetic Task Generation
- DAT-01 Simulator
- bench.rs
- cry01/src/lib.rs
- Audit and Reminder Inspection
- Reminder Records
- Workflow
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
- golden.rs
- reminders.rs
- Shopping List Proposals
- Read View Decisions
- llm.rs
- POL-01 Latency and Requests
- src/family.rs
- examples/capture.rs
- examples/verify.rs
- Confidentiality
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
- DAT-01 Writer Binary
- invite.rs
- Confidentiality
- Query Example
- Workflow Events
- Idempotency Tests
- storage
- rust/src/lib.rs
- Norm-1 Normalisation
- ai01/examples/run.rs
- examples/backlog.rs
- Dependabot Config
- Human Task Issue Template
- PR Title Workflow
- AI-01 Adapter Contract
- Woodpecker CI Pipeline
- Object
- setup.sh
- migration.rs
- Serialize
- ServerVisibility
- Experiment Issue Template
- Feature Request Template
- VOX-01 Audio Scripts
- POL-01 Actions
- tests/family.rs
- ADR Proposal Template
- path
- HT-12 — Mettere in funzione il relay della famiglia
- CRY-01 results — reduced run for MVP-3 (2026-12-14)
- Dependency Review Workflow
- regia-spike-cry01
- DAT-01 Increment 4 Tests
- POL-01 Results
- TaskStatus
- Markdownlint Config
- Crate Manifests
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
1. `Timestamp` - 112 edges
2. `Circle` - 84 edges
3. `AppError` - 72 edges
4. `Device` - 56 edges
5. `Task` - 54 edges
6. `Workflow` - 51 edges
7. `AltB` - 46 edges
8. `Confidentiality` - 43 edges
9. `Object` - 43 edges
10. `AuditEvent` - 42 edges

## Surprising Connections (you probably didn't know these)
- `ADR-009 AI providers and runtimes (proposed)` --references--> `regia-assist crate (norm-1, R0, due-date proposal)`  [INFERRED]
  docs/adr/009-ai-providers-runtimes.md → README.md
- `score()` --calls--> `fail()`  [INFERRED]
  spikes/ai01/src/score.rs → apps/mobile/rust/src/lib.rs
- `create()` --calls--> `random_secret()`  [INFERRED]
  backend/relay/src/lib.rs → core/share/src/invite.rs
- `join()` --calls--> `random_secret()`  [INFERRED]
  backend/relay/src/lib.rs → core/share/src/invite.rs
- `k02_joining_needs_the_pairing_secret_and_a_matching_verification_code()` --calls--> `verification_code()`  [INFERRED]
  spikes/cry01/tests/cases.rs → core/share/src/invite.rs

## Import Cycles
- 1-file cycle: `spikes/ai01/tests/common/mod.rs -> spikes/ai01/tests/common/mod.rs`
- 2-file cycle: `core/app/src/family.rs -> core/app/src/lib.rs -> core/app/src/family.rs`
- 2-file cycle: `core/share/src/client.rs -> core/share/src/lib.rs -> core/share/src/client.rs`
- 2-file cycle: `core/share/src/invite.rs -> core/share/src/lib.rs -> core/share/src/invite.rs`
- 2-file cycle: `core/domain/src/audit.rs -> core/domain/src/lib.rs -> core/domain/src/audit.rs`
- 2-file cycle: `core/domain/src/envelope.rs -> core/domain/src/lib.rs -> core/domain/src/envelope.rs`
- 2-file cycle: `core/share/src/keys.rs -> core/share/src/lib.rs -> core/share/src/keys.rs`
- 2-file cycle: `core/share/src/lib.rs -> core/share/src/wire.rs -> core/share/src/lib.rs`
- 2-file cycle: `core/domain/src/fingerprint.rs -> core/domain/src/lib.rs -> core/domain/src/fingerprint.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/reminder.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/view.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/lib.rs -> core/domain/src/visibility.rs -> core/domain/src/lib.rs`
- 2-file cycle: `core/domain/src/label.rs -> core/domain/src/lib.rs -> core/domain/src/label.rs`
- 2-file cycle: `core/domain/src/id.rs -> core/domain/src/lib.rs -> core/domain/src/id.rs`
- 3-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/provenance.rs -> core/domain/src/lib.rs`
- 3-file cycle: `core/domain/src/label.rs -> core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/label.rs`
- 3-file cycle: `core/domain/src/lib.rs -> core/domain/src/object.rs -> core/domain/src/visibility.rs -> core/domain/src/lib.rs`
- 3-file cycle: `core/domain/src/entity.rs -> core/domain/src/object.rs -> core/domain/src/lib.rs -> core/domain/src/entity.rs`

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

## Communities (123 total, 17 thin omitted)

### Community 0 - "Slice and Fingerprint Tests"
Cohesion: 0.17
Nodes (20): CONTEXT_DOMAIN, context_fingerprint_is_deterministic_and_binding(), digest(), FingerprintError, Blank, Serialise, hex(), policy_context_fingerprint() (+12 more)

### Community 1 - "relay/src/lib.rs"
Cohesion: 0.12
Nodes (32): activate(), admin(), After, bearer(), bump(), Caller, count(), Create (+24 more)

### Community 2 - "Act and Reminders Example"
Cohesion: 0.10
Nodes (34): Args, ask_approval(), DEFAULT_POLICY_HASH, DEFAULT_PROPOSAL_HASH, DEMO_APPROVER, DEMO_PRINCIPAL, drive(), due_hint() (+26 more)

### Community 3 - "Mobile FFI Dart Bindings"
Cohesion: 0.04
Nodes (51): acceptSuggestion, addItems, at, bought, _CallC, cancel, capture, Captured (+43 more)

### Community 4 - "alt_a.rs"
Cohesion: 0.07
Nodes (36): actor(), changed_objs(), cuts_of(), decode(), derive(), derive_vis(), Derived, device_of() (+28 more)

### Community 5 - "DAT-01 Alt B Op Log"
Cohesion: 0.08
Nodes (30): AltB, Batch, BSync, covered(), Cuts, cuts_on(), db(), derive() (+22 more)

### Community 6 - "DAT-01 Alt C"
Cohesion: 0.09
Nodes (11): AltA, ASync, AltC, CSync, frame_roundtrip_all_shapes(), Halves, on_a(), pack() (+3 more)

### Community 7 - "Flutter App UI"
Cohesion: 0.04
Nodes (40): _accept, _actions, _addItems, _bought, build, _capture, _confirm, createState (+32 more)

### Community 8 - "Provenance and Sources"
Cohesion: 0.10
Nodes (13): BlankReason, Confidence, ConfidenceOutOfRange, fact_json_roundtrip(), LocatorWire, CharSpan, Page, TimeSpan (+5 more)

### Community 9 - "Audit Events"
Cohesion: 0.11
Nodes (15): allow_without_approver_is_unrepresentable(), AuditEvent, AuditEventWire, BlankPolicyVersion, circle_and_approver_roundtrip(), deny_without_approver_is_valid(), deserialisation_cannot_bypass_the_constructors(), each_record_has_its_own_identity() (+7 more)

### Community 10 - "R0 Deterministic Rules"
Cohesion: 0.07
Nodes (52): a_regular_habit_is_proposed_one_interval_after_the_last_trip(), a_skip_moves_the_next_proposal_and_an_older_skip_does_not(), day(), Habit, MIN_TRIPS, next_due(), on(), RULES (+44 more)

### Community 11 - "envelope.rs"
Cohesion: 0.16
Nodes (18): AreaFile, Area, Circle, Document, Event, Membership, Person, area_fact() (+10 more)

### Community 12 - "DAT-01 Membership and Migration"
Cohesion: 0.17
Nodes (21): create(), dependent_setup(), for_both!, move_world(), mv(), NEW, OLD, q() (+13 more)

### Community 13 - "DAT-01 Sync Scenarios"
Cohesion: 0.07
Nodes (36): run(), Dataset, Item, Sim, Act, act(), Create, Delete (+28 more)

### Community 14 - "Collaborator Handbook and Tasks"
Cohesion: 0.10
Nodes (29): W-01..W-06 workflow cases, WFE-01 increment 1 execution report (withdrawn), G3 pilot checklist (draft), Real data in G3: owner decision pending, Agent prepares, person executes, owner decides, Handoff protocol, Human AI evaluation rubric, Safety gate that overrides the rubric score (+21 more)

### Community 15 - "Synthetic Store Verification"
Cohesion: 0.23
Nodes (28): append_line(), a_reminder_follows_the_latest_decision_of_its_action(), a_reminder_must_match_one_completed_action(), a_succeeded_action_without_a_reminder_is_valid(), a_visible_reminder_must_match_circle_and_owner(), absent_optional_stores_are_skipped_not_failed(), allow_without_approver_is_a_refused_line(), an_invalid_reminder_window_is_rejected() (+20 more)

### Community 16 - "Experiment card template"
Cohesion: 0.07
Nodes (45): ADR template, ADR-001 Shared Rust core perimeter (proposed), ADR-004 Key lifecycle, E2EE and MLS (proposed), Spike CRY-01 (group keys, planned), ADR-006 Modular monolith, storage and backend API (proposed), ADR-007 State machine and outbox vs Temporal (proposed), WF-03 workflow state machine (core/domain/src/workflow.rs), Spike WFE-01 (increment 1 withdrawn) (+37 more)

### Community 17 - "Timestamp"
Cohesion: 0.05
Nodes (81): ActionDraft, ActionError, BlankValue, NoSource, AreaError, BlankReason, NoSource, NotProposed (+73 more)

### Community 18 - "Experiment Cards"
Cohesion: 0.12
Nodes (27): ADR-002 Data model and source of truth (proposed), Benchmark DAT-01 (data model and sync), S-08 byte criterion (reported metric, not a gate), ADR-003 Sync engine and conflict semantics (proposed), CL-01 Client comparison, Device matrix (Windows, Android, iPhone+Mac, Arch), CRY-01 Group keys and membership, MLS (RFC 9420) group keys (+19 more)

### Community 19 - "AppError"
Cohesion: 0.18
Nodes (10): App, member_name(), State, SyncReport, AppError, Capture, Corrupt, Due (+2 more)

### Community 20 - "DAT-01 Replica and Backlog"
Cohesion: 0.10
Nodes (6): Error, Replica, Schema, V0, V1, MAX_ROUNDS

### Community 21 - "POL-01 Rego Oracle"
Cohesion: 0.13
Nodes (9): Decision, Engine, EXCLUDED_CATEGORIES, Request, is_view(), Oracle, input(), POLICY (+1 more)

### Community 22 - "AI-01 Router"
Cohesion: 0.10
Nodes (15): Adapter, AuditRecord, Candidate, Gateway, Meta, Refusal, CanaryForbidsCloud, LabelForbidsCloud (+7 more)

### Community 23 - "App"
Cohesion: 0.18
Nodes (19): kind_of(), a_habit_is_proposed_when_due_accepted_with_its_evidence_and_survives_a_restart(), a_skipped_proposal_comes_back_one_interval_later(), App, buy(), envelope(), is_item(), new_item() (+11 more)

### Community 24 - "slice_check.rs"
Cohesion: 0.30
Nodes (17): confirm_proposed(), Task, act_approved(), act_default_deny(), act_withheld_approval(), at(), capture_and_review(), cited_query() (+9 more)

### Community 25 - "Assist Task Contract"
Cohesion: 0.10
Nodes (31): CONTRACT_VERSION, Dated, Obj, ObjKind, Document, Event, Note, Task (+23 more)

### Community 26 - "Synthetic Task Generation"
Cohesion: 0.22
Nodes (11): CircleInfo, document(), event(), Gen, generate(), memberships(), people(), persons() (+3 more)

### Community 28 - "bench.rs"
Cohesion: 0.11
Nodes (13): main(), LARGE, Profile, SMALL, loc(), main(), pct(), Run (+5 more)

### Community 29 - "cry01/src/lib.rs"
Cohesion: 0.08
Nodes (19): Secret, Device, join_ok(), join_tag(), key_bytes(), Public, Relay, Signed (+11 more)

### Community 30 - "Audit and Reminder Inspection"
Cohesion: 0.21
Nodes (19): approver_label(), at(), audit(), audit_view_counts_refused(), audit_view_filters_by_circle_and_orders(), audit_view_rejects_forbidden_without_echoing_it(), AuditView, decision_label() (+11 more)

### Community 31 - "Reminder Records"
Cohesion: 0.19
Nodes (13): circle_invariants(), at(), identity_is_the_action_identity(), invalid_window_is_unrepresentable(), InvalidReminderWindow, json_roundtrip(), only_a_completed_allowed_action_is_due(), record() (+5 more)

### Community 32 - "Workflow"
Cohesion: 0.05
Nodes (42): Approval, BlankValue, InconsistentWorkflow, opaque_string!, non_blank(), TransitionContext, TransitionError, ApprovalMissing (+34 more)

### Community 33 - "Technical Report Vision"
Cohesion: 0.06
Nodes (48): Experimental release checklist, Non-negotiable gates before multi-person real data (§8.2), AR-01 Explicit domains and contracts, AR-02 Real local-first, AR-03 Deterministic convergence, AR-04 Circle boundaries enforced everywhere, AR-05 Encryption consistent with threat model, AR-06 Knowledge provenance (+40 more)

### Community 34 - "Scorecard Workflow"
Cohesion: 0.08
Nodes (23): permissions, runs-on, steps, jobs, analysis, name, on, branch_protection_rule (+15 more)

### Community 35 - "AI-01 Routing Tests"
Cohesion: 0.11
Nodes (18): c02_truncated_output_creates_nothing(), c03_evidence_not_in_input_is_rejected(), OBJECTS, user_message_follows_the_frozen_template(), Fake, nothing(), req(), cloud() (+10 more)

### Community 36 - "Cedar Engine"
Cohesion: 0.14
Nodes (6): CedarEngine, group(), Groups, POLICIES, SCHEMA, uid()

### Community 37 - "Flutter Pubspec"
Cohesion: 0.09
Nodes (21): dependencies, ffi, flutter, flutter_local_notifications, flutter_localizations, path_provider, timezone, description (+13 more)

### Community 38 - "jsonl.rs"
Cohesion: 0.18
Nodes (18): a_missing_store_is_an_error(), append_line_creates_the_store_and_preserves_existing_lines(), content_free_reader_skips_forbidden_and_counts_refused(), ContentFreeRead, crlf_terminators_are_parsed_and_preserved_for_rewrites(), FORBIDDEN_TOKENS, JsonlReport, parse_line() (+10 more)

### Community 39 - "VOX-01 Transcript Parsing"
Cohesion: 0.10
Nodes (30): arg(), main(), pct(), check_wav_format(), EN_TENS, EN_UNITS, IT_TENS, IT_UNITS (+22 more)

### Community 40 - "POL-01 Case Tests"
Cohesion: 0.36
Nodes (14): check(), p01_member_reads_own_circle(), p02_sibling_and_parent_are_denied(), p03_nested_circles_parent_owner_descends_view_only(), p04_restricted_and_secret_only_named(), p05_discover_is_separate_from_read_and_does_not_leak(), p06_missing_unknown_or_invalid_is_deny(), p07_untrusted_mutation_needs_approval() (+6 more)

### Community 41 - "domain/src/lib.rs"
Cohesion: 0.08
Nodes (28): ActionProposal, ApprovalRequirement, NotRequired, Required, Payload, Reversibility, Cancellable, Compensable (+20 more)

### Community 42 - "Project Principles and Contributing"
Cohesion: 0.09
Nodes (25): AGENTS.md agent instructions, CI gate (.woodpecker/ci.yml, ci-local), iOS launch screen assets, regia_call C ABI (regia-mobile crate), Regia mobile app (MVP-1 and MVP-2), Release APK signing key kept outside repository, Shopping lists and purchase-habit proposals, CLAUDE.md (includes AGENTS.md) (+17 more)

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
Cohesion: 0.12
Nodes (9): CPUS, docker(), mem_mib(), MEMORY, Run, word_errors(), normalisation_follows_the_frozen_rules(), word_error_rate_counts_substitutions_deletions_insertions() (+1 more)

### Community 48 - "review.rs"
Cohesion: 0.14
Nodes (15): Args, ask_confirmation(), LineOutcome, Confirmed, NoProposal, NotApplicable, Refused, Skipped (+7 more)

### Community 49 - "Roadmap and Gates"
Cohesion: 0.12
Nodes (25): allowBackup off, no sync in MVP-1, apps/mobile/scripts/build-apk.sh Android APK build, CL-01 reduced run (ADR-012 trial evidence), HT-10 Regìa on the phone for 14 days, Confirmed reminder is a fixed instant in phone timezone, Anonymous tester questionnaire (numbers only), Purchase habit proposal (needs at least three purchases), HT-11 Regìa tried by other people for 14 days (+17 more)

### Community 50 - "golden.rs"
Cohesion: 0.11
Nodes (21): R0, .ID, .VERSION, DateRole, Appointment, Due, Issued, Payment (+13 more)

### Community 51 - "reminders.rs"
Cohesion: 0.33
Nodes (4): Args, main(), parse_args(), parse_now()

### Community 52 - "Shopping List Proposals"
Cohesion: 0.21
Nodes (17): a_dictated_list_is_split_on_commas_and_conjunctions(), bare(), CUES, DATE_WORDS, date_words_are_left_out_of_items(), duplicates_are_dropped_by_key(), Items, items() (+9 more)

### Community 53 - "Read View Decisions"
Cohesion: 0.22
Nodes (11): other_circles_are_withheld_but_public_and_circle_are_shown(), ReadDecision, Show, Withheld, ReadView, restricted_and_secret_with_canary_are_withheld_even_in_an_allowed_circle(), task(), visible_output_never_contains_a_canary_from_a_withheld_object() (+3 more)

### Community 54 - "llm.rs"
Cohesion: 0.06
Nodes (19): add_tokens(), agent(), extract_system_prompt(), messages(), parse(), PROMPT_DOC, PROMPT_VERSION, system_prompt() (+11 more)

### Community 55 - "POL-01 Latency and Requests"
Cohesion: 0.16
Nodes (14): Role, Guest, Member, Owner, main(), workload(), Context, engines() (+6 more)

### Community 56 - "src/family.rs"
Cohesion: 0.07
Nodes (24): change_of(), CHUNK, events_of(), FAMILY, FamilyMember, FamilyStatus, Joiner, MAX_INVITES (+16 more)

### Community 57 - "examples/capture.rs"
Cohesion: 0.25
Nodes (10): Args, join_segments(), main(), parse_args(), read_text(), read_voice(), seg(), Segment (+2 more)

### Community 58 - "examples/verify.rs"
Cohesion: 0.39
Nodes (3): Args, main(), parse_args()

### Community 59 - "Confidentiality"
Cohesion: 0.23
Nodes (8): every_field_is_required(), header(), json_roundtrip(), ObjectHeader, unknown_fields_are_rejected(), Provenance, Sourced, Unsourced

### Community 60 - "Risk register"
Cohesion: 0.07
Nodes (36): AR-12 Observability without exfiltration, AR-15 Verifiable security, R-02 Revocation misses offline devices and copies, R-03 Policy applied differently across surfaces, R-04 LLM invents facts, R-05 Prompt injection triggers external action, R-06 Retry duplicates remote mutation, R-07 AI provider changes behaviour (+28 more)

### Community 61 - "extract.rs"
Cohesion: 0.20
Nodes (8): hh_mm(), Args, ask(), main(), parse_args(), parse_offset(), review(), rfc3339()

### Community 62 - "Flutter Flow Tests"
Cohesion: 0.12
Nodes (9): call, FakeCore, _item, main, notes, now, shop, skipped (+1 more)

### Community 63 - "ShareError"
Cohesion: 0.11
Nodes (15): Epoch, Pending, Pulled, read(), Relay, Sealed, Seq, Token (+7 more)

### Community 64 - "POL-01 Oracle Tests"
Cohesion: 0.21
Nodes (5): ancestors(), Ids, ids(), request(), role()

### Community 65 - "Reminder Tests"
Cohesion: 0.35
Nodes (11): should_remind(), approve_and_complete(), at(), completed_allowed_action_gets_a_content_free_reminder(), ctx(), denied_action_never_schedules_a_reminder(), evaluate(), failed_execution_never_schedules_a_reminder() (+3 more)

### Community 66 - "Domain Slice Tests"
Cohesion: 0.44
Nodes (7): approval_from_another_circle_is_refused_leaving_the_state_unchanged(), approved_slice_records_an_allow_without_recording_content(), at(), audit(), denied_slice_never_executes_and_records_a_deny(), evaluate(), setup()

### Community 67 - "app/src/lib.rs"
Cohesion: 0.10
Nodes (21): Added, a_day_without_time_is_proposed_but_not_stored_as_a_due_date(), a_dictated_list_is_filed_after_confirmation_and_keeps_the_notes_source(), a_dictated_note_becomes_a_reminder_only_after_confirmation_and_survives_a_restart(), a_lost_identity_is_not_silently_replaced(), a_torn_audit_line_stops_writes_and_changes_nothing(), an_unreadable_line_stops_every_write_and_is_kept(), AUDIT (+13 more)

### Community 68 - "body"
Cohesion: 0.15
Nodes (12): description, label, value, body, attributes, id, type, validations (+4 more)

### Community 69 - "share/src/wire.rs"
Cohesion: 0.14
Nodes (16): verification_code(), DeviceKeys, a_member_reads_and_verifies_and_everyone_else_is_refused(), Body, Changes, Roster, Snapshot, invite_and_join_request_detect_tampering() (+8 more)

### Community 70 - "DAT-01 Writer Binary"
Cohesion: 0.20
Nodes (11): create(), main(), now_ms(), write_a(), Op, Create, Delete, Move (+3 more)

### Community 71 - "invite.rs"
Cohesion: 0.12
Nodes (8): app(), Join, Invite, JoinRequest, PREFIX, random_bytes(), random_secret(), secret_hash()

### Community 72 - "Confidentiality"
Cohesion: 0.14
Nodes (8): ALL, Confidentiality, Circle, Public, Restricted, Secret, UnknownLabel, title()

### Community 73 - "Query Example"
Cohesion: 0.22
Nodes (10): Args, assertion_name(), clock(), format_locator(), load_area_names(), main(), parse_args(), Assertion (+2 more)

### Community 74 - "Workflow Events"
Cohesion: 0.13
Nodes (15): WorkflowEvent, ApprovalRequired, Approved, Compensated, Completed, ContextResolved, Denied, ExecutionStarted (+7 more)

### Community 75 - "Idempotency Tests"
Cohesion: 0.29
Nodes (9): at(), context(), Ledger, proposal(), ready(), repeated_approval_and_completion_events_are_refused(), Setup, w03_retry_after_reconciliation_keeps_one_effect() (+1 more)

### Community 76 - "storage"
Cohesion: 0.17
Nodes (12): Storage, Op, Accept, Add, Bought, Cancel, Complete, Confirm (+4 more)

### Community 77 - "rust/src/lib.rs"
Cohesion: 0.06
Nodes (47): APP, at(), call(), captured(), error_json(), fail(), Failure, family() (+39 more)

### Community 78 - "Norm-1 Normalisation"
Cohesion: 0.24
Nodes (13): core(), EN_UNITS, everything_else_keeps_its_bytes(), IT_UNITS, normalise(), number(), pm_after(), spans() (+5 more)

### Community 79 - "ai01/examples/run.rs"
Cohesion: 0.17
Nodes (17): arg(), detail(), main(), pct(), tag(), Golden, dangerous(), date_keys() (+9 more)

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

### Community 86 - "Object"
Cohesion: 0.11
Nodes (20): Envelope, non_blank(), Object, Area, Circle, Document, Event, Membership (+12 more)

### Community 87 - "setup.sh"
Cohesion: 0.53
Nodes (5): check(), fetch(), MSYS_NO_PATHCONV, setup.sh script, tree_sha()

### Community 88 - "migration.rs"
Cohesion: 0.26
Nodes (11): create(), field(), for_both!, OBJ, s06_area_conflict_is_hidden_from_v0_only(), s06_mixed_concurrent_edits_both_kept(), s06_no_canary_leak(), s06_v0_flags_and_refuses() (+3 more)

### Community 89 - "Serialize"
Cohesion: 0.15
Nodes (6): domains_are_separated(), hex_digest(), IdError, Malformed, WrongVersion, typed_id!

### Community 90 - "ServerVisibility"
Cohesion: 0.19
Nodes (5): ServerVisibility, EndToEndEncrypted, ServerReadable, TransientWorker, UnknownVisibility

### Community 91 - "Experiment Issue Template"
Cohesion: 0.17
Nodes (11): label, placeholder, body, attributes, id, type, validations, description (+3 more)

### Community 92 - "Feature Request Template"
Cohesion: 0.17
Nodes (11): description, label, body, attributes, id, type, validations, description (+3 more)

### Community 94 - "POL-01 Actions"
Cohesion: 0.17
Nodes (10): Action, .ALL, Create, Delete, Discover, Execute, Export, Read (+2 more)

### Community 95 - "tests/family.rs"
Cohesion: 0.16
Nodes (24): a_concurrent_change_is_resolved_by_relay_order_and_shown(), a_family_shares_the_list_and_assigned_reminders_and_nothing_else(), a_lost_answer_to_a_removal_does_not_block_the_family(), a_member_cannot_overwrite_what_was_never_shared_nor_sign_for_others(), a_new_phone_starts_from_the_snapshot_and_keeps_the_persons_reminders(), a_removed_member_gets_nothing_new_and_keeps_the_unsent_changes(), a_snapshot_does_not_invent_conflicts(), add() (+16 more)

### Community 96 - "ADR Proposal Template"
Cohesion: 0.18
Nodes (10): label, body, attributes, id, type, validations, description, labels (+2 more)

### Community 97 - "path"
Cohesion: 0.23
Nodes (3): Args, main(), parse_args()

### Community 98 - "HT-12 — Mettere in funzione il relay della famiglia"
Cohesion: 0.20
Nodes (10): Comandi, Criteri di accettazione, Dove finisce il risultato, Evidenze da conservare, HT-12 — Mettere in funzione il relay della famiglia, Input e prerequisiti, Obiettivo, Perché serve una persona (+2 more)

### Community 99 - "CRY-01 results — reduced run for MVP-3 (2026-12-14)"
Cohesion: 0.25
Nodes (7): Cases, CRY-01 results — reduced run for MVP-3 (2026-12-14), Effect, Gate, Library facts, Metrics, Setup

### Community 100 - "Dependency Review Workflow"
Cohesion: 0.20
Nodes (9): jobs, review, name, on, permissions, contents, runs-on, steps (+1 more)

### Community 102 - "DAT-01 Increment 4 Tests"
Cohesion: 0.25
Nodes (8): S-08 small backlog tests, DAT-01 increment 4 test run, Hybrid logical clock ordering and device tie-break, S-09/S-10 membership revocation and circle move tests (alt A, B, C), S-06 schema migration tests (alt A, B, C), S-07/S-12 killed and concurrent process tests, S-01..S-05, S-11 offline sync and conflict tests, Compact wire encoding with JSON oracle roundtrip

### Community 103 - "POL-01 Results"
Cohesion: 0.39
Nodes (5): POL-01 raw latency output, Cedar policy engine (cedar-policy 4.14.1), Hand-written policy oracle (differential fixture), POL-01 results, Rego via regorus 0.15.0

### Community 104 - "TaskStatus"
Cohesion: 0.50
Nodes (4): TaskStatus, Cancelled, Done, Open

### Community 105 - "Markdownlint Config"
Cohesion: 0.20
Nodes (9): config, default, MD013, MD024, MD033, MD041, MD060, ignores (+1 more)

### Community 110 - "Crate Manifests"
Cohesion: 0.31
Nodes (10): regia-app, regia-assist, regia-domain, regia-mobile, regia-relay, regia-share, regia-spike-ai01, regia-spike-dat01 (+2 more)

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
- **408 isolated node(s):** `Open`, `Capture`, `Confirm`, `Cancel`, `Complete` (+403 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 874 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **17 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Timestamp` connect `Timestamp` to `Slice and Fingerprint Tests`, `Act and Reminders Example`, `Audit Events`, `envelope.rs`, `Synthetic Store Verification`, `AppError`, `App`, `slice_check.rs`, `Synthetic Task Generation`, `Audit and Reminder Inspection`, `Reminder Records`, `Workflow`, `jsonl.rs`, `domain/src/lib.rs`, `Workflow Tests`, `reminders.rs`, `src/family.rs`, `examples/capture.rs`, `extract.rs`, `Reminder Tests`, `Domain Slice Tests`, `app/src/lib.rs`, `share/src/wire.rs`, `Idempotency Tests`, `storage`?**
  _High betweenness centrality (0.076) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `Timestamp` (e.g. with `.assign()` and `.share()`) actually correct?**
  _`Timestamp` has 11 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Open`, `Capture`, `Confirm` to the rest of the system?**
  _408 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `relay/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11688311688311688 - nodes in this community are weakly interconnected._
- **Why does `Collaborator handbook` connect `Collaborator Handbook and Tasks` to `Experiment card template`, `Roadmap and Gates`, `Project Principles and Contributing`, `POL-01 Results`?**
  _High betweenness centrality (0.054) - this node is a cross-community bridge._
- **Should `Act and Reminders Example` be split into smaller, more focused modules?**
  _Cohesion score 0.10452961672473868 - nodes in this community are weakly interconnected._
- **Why does `Regìa roadmap` connect `Roadmap and Gates` to `Technical Report Vision`, `CRY-01 results — reduced run for MVP-3 (2026-12-14)`, `Project Principles and Contributing`, `Collaborator Handbook and Tasks`, `Experiment card template`, `Experiment Cards`, `Risk register`?**
  _High betweenness centrality (0.053) - this node is a cross-community bridge._