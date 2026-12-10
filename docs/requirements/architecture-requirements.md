# Architecture requirements (AR-01 … AR-18)

Source: technical report v1.0 §2. Status values: `open` (no evidence yet), `partial`, `verified` (reproducible
evidence stored). Every requirement needs a verification method and an owner before Gate G0 closes.

| ID | Property | Evidence required | Verification method | Owner | Status |
|---|---|---|---|---|---|
| AR-01 | Explicit domains and contracts | Versioned schema, API contracts, tested migrations | Contract + migration tests | @AlessioBrillo | partial (`regia-domain` types; entity schema v0 + contract suite, no migrations yet) |
| AR-02 | Real local-first | Operations in airplane mode; later sync verified | E2E offline scenarios (WF-04) | @AlessioBrillo | open |
| AR-03 | Deterministic convergence | Property-based tests, network-partition simulation | DAT-01 benchmark | @AlessioBrillo | partial (DAT-01 increments 1-4 executed in `spikes/dat01`; ADR-002/003 still proposed) |
| AR-04 | Circle boundaries enforced everywhere | Negative tests on API, sync, search, cache, notifications, export, prompt, audit | Security test suite | @AlessioBrillo | partial (`ReadView` on capture/query; audit and reminder records scoped by circle in the demo verifier and read views; API, sync, search, cache, notifications, export, prompt and backend audit still open) |
| AR-05 | Encryption consistent with the threat model | Threat model, key lifecycle, revocation/rotation/recovery tests | CRY-01 spike | @AlessioBrillo | partial (threat model baseline, `docs/threat-model`; no evidence yet) |
| AR-06 | Knowledge provenance | Every extracted fact keeps source, position, timestamp, confidence, confirmation state | Type-level invariants + automated test | @AlessioBrillo | partial (`Provenance`, `Fact` with confidence; enforced on every entity by the v0 contract suite) |
| AR-07 | Governed agent | Every mutating tool call has a policy decision, approval, state and correlated audit | Policy + action tests | @AlessioBrillo | partial (domain slice: policy decision, explicit approval, workflow state and correlated audit with approver and target circle; no runtime, persistence or resume) |
| AR-08 | Resumable workflows | Crash/timeout injection; resume without duplicate side effects | Fault injection (WP5) | @AlessioBrillo | partial (domain contract tests in `core/domain/tests/idempotency.rs`; WFE-01 increment 1 withdrawn, redo pending) |
| AR-09 | Replaceable AI providers | Common interface, contract tests, per-task benchmarks | Adapter contract tests | @AlessioBrillo | partial (AI-01 contract, router and R0 baseline; R3/R4 not yet run) |
| AR-10 | Explicit degradation | Recognisable UI state; no false success; safe non-AI alternatives | UX + failure tests | @AlessioBrillo | open |
| AR-11 | Data portability | Verified export/import; deletion tests; projection consistency | Round-trip + deletion tests | @AlessioBrillo | open |
| AR-12 | Observability without exfiltration | Correlated traces without personal payloads by default; controlled audit access | Log-leak tests | @AlessioBrillo | partial (content-free audit/reminder shapes, forbidden-token checks and read-only views; no telemetry backend, retention or controlled audit access) |
| AR-13 | Modular evolution | Bounded contexts, internal APIs, data ownership, backward-compatible migrations | Review + migration tests | @AlessioBrillo | open |
| AR-14 | Different experiences, common rules | Same policies and source of truth for all profiles | Cross-surface policy tests | @AlessioBrillo | open |
| AR-15 | Verifiable security | Threat modeling, abuse suite, isolation tests, independent review before widening trials | Security review gate | @AlessioBrillo | partial (threat model baseline; review not done) |
| AR-16 | One capture surface, many areas | Any text or voice input becomes proposed, sourced objects filed into the right area, findable visually and by question | Cited-query and capture golden sets (AI-01, WF-01/02) | @AlessioBrillo | partial (text and voice-transcript capture, rule-based area review, cited query, due date proposed by `norm-1` + R0 and confirmed by a person, reminder from the confirmed date; synthetic examples only, no model runtime, no client) |
| AR-17 | Organisations with roles | Teams and organisations as circles with roles, same policy engine and source of truth as personal use | Cross-circle policy tests; defined at G4 | @AlessioBrillo | open (G4) |
| AR-18 | Agile practices as derived views | Backlog, sprint, review and retrospective are views over tasks, projects and events, never a second source of truth | Projection-consistency tests; defined at G4 | @AlessioBrillo | open (G4) |

## Statements that need a precise specification before implementation (report §2.1)

- **"Zero loss"** must declare which operations, data types and conflicts are covered; verify each user intention in a
  scenario matrix.
- **"Immediate revocation"** stops future access via server and updated keys; it cannot delete copies or information
  already seen. UX and threat model must say so.
- **"E2EE and cloud AI"** are compatible only if it is stated which content is decrypted, by whom, where, for what and
  with what consent.
- **"Sensitivity classification recall ≥ 95%"** needs a taxonomy, a representative dataset, false-negative handling and
  a fail-safe policy; a model classification must never be the only control for sending data to a cloud.
- **"99.9% critical notification SLO"** needs the measured event, dependencies, window, exclusions and behaviour when
  push/telephony are outside Regìa's control.
- **"Data in the EU"** must be verified per provider, sub-processor, log, support, backup, inference and telemetry.
