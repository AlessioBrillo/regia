# Architecture Decision Records

Template: [`0000-template.md`](0000-template.md). Status lifecycle: `proposed → accepted | rejected | superseded`, or
`deferred` until a named fact wakes it. *In trial* means that the app runs on it, not that it was chosen.
An ADR is accepted only with reproducible evidence from an [experiment](../experiments/TEMPLATE.md).

| ADR | Decision | Status | Scheduled (evidence · gate) |
|---|---|---|---|
| [001](001-rust-core-perimeter.md) | Perimeter of the shared Rust core | proposed (in trial since 2026-12-10) | DAT-01 + CL-01 · G1 |
| [002](002-data-model-source-of-truth.md) | Data model and source of truth | accepted (trial, SQLite, 2026-12-27) | DAT-01 + the measure on a phone |
| [003](003-sync-engine-conflict-semantics.md) | Sync engine and conflict semantics | accepted (trial, MVP-3, 2026-12-14) | DAT-01 + MVP-3 · G1 |
| [004](004-key-lifecycle-e2ee-mls.md) | Key lifecycle, E2EE and MLS | accepted (trial, MVP-3, 2026-12-14) | [CRY-01 reduced](../experiments/cry-01/results-mvp3.md) · G1 |
| [005](005-policy-engine.md) | Policy engine and label taxonomy | deferred (2026-12-27; Cedar to start from) | With the first action outside Regìa |
| [006](006-backend-modular-monolith.md) | Modular monolith, storage, backend API | deferred (2026-12-24) | When a server must do more than carry ciphertext |
| [007](007-workflow-runtime.md) | State machine + outbox vs Temporal | deferred (2026-12-24) | With the first outside effect that a retry could repeat |
| [008](008-ai-gateway-task-router.md) | AI gateway and task router | accepted (trial, 2026-12-25) | [AI-01](../experiments/AI-01-ai-gateway-runtimes.md) · G1 |
| [009](009-ai-providers-runtimes.md) | On-device and cloud AI runtimes | proposed (waiting for AI-01 runs) | [AI-01](../experiments/AI-01-ai-gateway-runtimes.md), [VOX-01](../experiments/VOX-01-voice-capture.md) · G1 |
| [010](010-telemetry-and-audit.md) | Telemetry and audit | accepted (trial, 2026-12-25) | Vertical slice · G2 |
| [011](011-search-and-indexes.md) | Search and indexes | accepted (trial, 2026-12-27) | [ASK-01](../experiments/ask-01/rules-ask-v1.md) |
| [012](012-native-vs-cross-platform.md) | Native vs cross-platform clients | proposed (Flutter trial in progress, 2026-12-10) | CL-01 (reduced run for MVP-1) · G1 |
