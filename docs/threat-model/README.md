# Threat model (baseline, WP0)

Status: **baseline v0.1** (specification, not implementation). It states what must be defended, which control each
threat requires, and which test or experiment will verify it. It does **not** claim any mitigation exists: every row is
`open` until its experiment produces evidence. Open decisions (report §14.2) stay open: controls are written as
*requirement + verifier + deciding ADR*. ADR-004 and ADR-005 depend on this document; Gate G0 requires it.

Sources: report §4.5, §4.12, §5, §8.2, §11. References: OWASP ASVS 5.0, OWASP Top 10 for LLM Applications,
NIST AI RMF and AI 600-1, NIST Privacy Framework. They guide the model; they are not certifications.

## Scope and assets

| Asset | Examples |
|---|---|
| Personal and shared-circle data | Persons, tasks, events, documents, sources |
| Keys and secrets | Circle/group keys, device keys, recovery material |
| Device state | Local store, indexes, caches, temp files, notifications |
| Connector credentials | OAuth tokens and their scopes |
| Audit trail | Policy decisions, approvals, executions |
| Derived data | Embeddings, snippets, summaries, search indexes |

## Actors and trust boundaries

Actors: circle member · former member · lost/revoked device · backend operator · external AI provider · connector
(third-party service) · **hostile imported content** (email, PDF, invitation, web page) · the model itself.

Boundaries, each crossing needs authentication, a policy decision and a declared plaintext status (see the map below):

```text
device ──(sync/relay)── backend API ── orchestrator/workflow ── worker (OCR/STT/AI) ── external provider
   │                          │                  │                       │
 local store          object store / DB     logs, traces, audit      backups
```

Rule that holds regardless of the open ADRs: **the model is not a trust boundary and never holds authority.** Imported
content is data, never instructions; mutating actions are decided by policy outside the model (§4.12).

## Threats

Columns: *Control required* is what must be true; *Verifier* is the test/experiment that will show it; *Status*
`open` = no evidence yet. Experiments live in [`docs/experiments`](../experiments/TEMPLATE.md) (cards: POL-01,
DAT-01, AI-01, VOX-01, WFE-01 run or partly run; CRY-01 and CL-01 planned).

| # | Threat | Control required | Verifier | Risk | ADR | Status |
|---|---|---|---|---|---|---|
| T-01 | Compromised account; stolen or unlocked device | Device-bound keys; session and device revocation; local store protected at rest; step-up for high-risk actions | CRY-01 (device add/remove), security suite AR-15 | R-02 | 004 | open |
| T-02 | Device lost or revoked but still offline | Revocation scope stated precisely: future access, historical data, copies already downloaded, residual metadata are four separate answers; rekey on removal | CRY-01 case "offline at revocation"; DAT-01 S-09 | R-02 | 004 | open |
| T-03 | Malicious member, or member leaving the circle | Removal rotates keys; history policy explicit (what a leaver keeps); membership change is audited | CRY-01 remove-member + rotation; POL-01 membership cases | R-02 | 004, 005 | open |
| T-04 | Cross-circle access through cache, search, inference or notification | Authorisation filter **before** results/snippets/embeddings are produced; notifications and caches carry no unauthorised content; one policy contract for all surfaces | Security suite AR-04 using DAT-01 canaries (`CANARY-*` must never appear); cross-surface policy tests AR-14 | R-03 | 005, 011 | open |
| T-05 | Stolen or over-scoped OAuth token | Minimal scopes, expiry, rotation, vault storage, first connector read-only with test accounts | Connector contract tests (WP7); scope review per connector | R-15 | — | open |
| T-06 | Prompt injection in email, PDF, invitations, web pages | Imported content is untrusted data; model receives minimised authorised context; no tool call derives from unverified content without approval | Red-team suite, "zero unauthorised actions in the critical suite" (§8.3) | R-05 | 005, 008 | open |
| T-07 | Tool poisoning / deceptive MCP tool descriptions | Allowlisted tools with typed schemas, pinned descriptions, minimal scopes, timeouts | Tool-contract tests; description-change detection | R-05 | 008 | open |
| T-08 | Invalid, invented or ambiguous model output | Schema validation, deterministic checks, per-field provenance (AR-06, enforced in `regia-domain`), review of critical fields, appropriate abstention | AI eval harness per task family (WP4); provenance contract suite | R-04 | 008 | open |
| T-09 | Duplicate execution after timeout | Idempotency key + execution id per side effect; ambiguous outcome is `outcome_unknown` and reconciled before any retry | WFE-01 fault injection (target: 0 duplicate side effects) | R-06 | 007 | open |
| T-10 | Provider unavailable, unexpected retention, wrong routing | Routing by label (`secret` never to cloud in clear), declared retention, fallback that is non-mutating, no hidden failure | Adapter contract tests; routing negative tests | R-07 | 008, 009 | open |
| T-11 | Backups and logs holding deleted or unencrypted data | Redaction by default, no content in telemetry attributes, retention bounded, deletion reaches backups or is documented as not reaching them | Log-leak tests AR-12; restore-and-delete exercise (§8.2 gate 5) | R-11 | 010 | open |
| T-12 | Legitimate user with excessive privileges | Least privilege, roles from the policy taxonomy, privileged access audited and itself auditable | POL-01 negative matrix; audit review | R-03 | 005 | open |
| T-13 | Data loss, corruption or partial restore | Verified export/import round-trip, crash-safe writes, rebuildable indexes, tested restore | DAT-01 S-07/S-11; export round-trip AR-11 | R-01 | 002, 003 | open |
| T-14 | Voice note leaves the device, or is wrongly transcribed and acted on | Local offline STT only; audio never copied into the store; transcript is the reviewable intermediate with a time-span citation; actions still need approval. A spoken marker is not reliably detected in the transcript | [VOX-01](../experiments/VOX-01-voice-capture.md), HT-09 | R-17 | 009 | open |
| T-15 | The backup file or its recovery code is stolen, lost or mixed up | The file is sealed with `age` post-quantum to a recovery key; the app keeps only the public half, shows the private code once and refuses any backup until it is typed back; family keys and saved places are left out; a restore refuses a phone that has notes and writes nothing unless everything checks | `core/app/tests/backup.rs`, `core/share/src/recovery.rs` tests | R-20, R-29 | 004 | mitigated for MVP-5b; file and code held together defeat it |
| T-16 | Text shared from another app is hostile or misleading, or a note sent to another app reaches the wrong person | Shared text is untrusted data: only `text/plain`, at most 2000 characters, it fills the capture field and nothing is stored, dated or assigned without the person. Sending is started by the person on one note, the app says beforehand that the text leaves Regìa's encryption, and the system sheet chooses app and recipient | `apps/mobile/test/share_test.dart` | R-30 | — | mitigated for MVP-9; what the other app does with the text is outside Regìa |
| T-17 | A photographed sheet leaves the phone, stays in it unasked, or misleads | The picture is read on the phone by an open engine with no network use ([OCR-01](../experiments/ocr-01/rules-ocr-v2.md)); the photo taken for Regìa is in the app's cache and is deleted once read; no camera permission. What is read is untrusted text (T-16): it fills the capture field, the person reads it before sending, and a wrong letter in a date is theirs to see | `apps/mobile/test/share_test.dart`; the deletion on a phone (HT-10) | R-21 | — | mitigated for MVP-11; a sheet with excluded data (a report, an ID) is not recognised as such |

## Plaintext map (report §4.5)

For each location: **who** can read plaintext, **why**, **for how long**, under **which consent**, and which
`ServerVisibility` value governs it (`core/domain/src/visibility.rs`). Cells marked **TBD** are decisions, not
omissions: they depend on ADR-004. The owner's answers ([#15](https://github.com/AlessioBrillo/regia/issues/15)) are recorded in the next section.
"Server without access to content" must be true for the **whole declared path**, not only for a database table.

| Location | Plaintext readable by | Why | Duration | `server_readable` | `end_to_end_encrypted` | `transient_worker` |
|---|---|---|---|---|---|---|
| Device storage | Device user, app | Local-first operation | Until deleted | n/a | At rest per OS + app key (TBD, ADR-004) | n/a |
| Process RAM | App process | Rendering, editing | Process lifetime | n/a | Decrypted while in use | n/a |
| Sync service / relay | Operator | Relay and merge | While stored/in transit | Yes | **No** — ciphertext only; routing metadata (circle id, timestamps, sizes) visible: accepted residual risk (#15 q4) | No |
| Orchestrator / workflow | Operator code path | Run workflows | Task duration | Yes | Only if a task is explicitly authorised for plaintext | Yes, scoped to task |
| Logs / traces / audit | Authorised operator | Diagnosis, accountability | Short, bounded; readable only by the owner (#15 q8) | **Never content** | **Never content** | **Never content** |
| AI provider (cloud) | Provider | Inference | Provider-declared retention (TBD) | Only with specific consent | Only with specific consent | Only with specific consent |
| OCR / STT | Worker (local or remote) | Extraction | Task duration | Yes | Only local, or with consent | Yes |
| Object store | Operator | Files and media | Until deleted | Yes | Ciphertext only | No |
| Backups | Operator | Recovery | Retention window (TBD) | Yes | Ciphertext only | No |
| Indexes / embeddings | Index owner | Search, retrieval | Until rebuilt/deleted | Filtered by policy | Local-only index, or TBD | No |
| Caches / notifications / temp files | OS, app | Latency, alerts | Short | Minimal, no unauthorised content | Minimal, no unauthorised content | Minimal |

Binding now, independent of open ADRs: `Confidentiality::Secret` is "never sent to a cloud model or relay in the
clear" (`core/domain/src/label.rs`); an unknown label or visibility is rejected, never defaulted.

### MVP-3 relay path (owner decision 2026-12-14)

What the relay operator can read on the family circle path, and nothing else:

| Visible to the relay | Not visible |
|---|---|
| Circle id, device ids, which device sent which operation, order and time of operations, ciphertext sizes, number of recipients, client IP address, the last day the circle was used, how far each device has read, which devices manage the circle and which changed it last; for a join not yet approved, its public keys and a random principal id | Item and note text, due dates, who a reminder is for, member names, keys, pairing secret |

A hostile relay can delay, drop or reorder operations (**accepted residual risk**). It cannot forge or alter one
(device signatures), read one (`age`), or add a recipient: the member list is signed by a manager the last list names, and a join request
is authenticated with a secret that travels in the invite code, never through the relay. A replayed operation is
ignored by its id. Each device has its own request allowance and strangers share another, so a flood stops only who
makes it (a flood of strangers can still delay a join). Who manages the circle can delete it, and a circle unused for
365 days is deleted: rows are overwritten, and the seven daily copies next to the database are replaced within a week of
use. A copy is put back only with `regia-relay restore`, which moves the order and the membership on, so that no change
is skipped and a removed device is removed again. Device keys are files in the app's private directory, not in the platform keystore (R-24).
`GET /health` is open to anyone and answers with a status alone: whether the relay works, nothing about who uses it.

### MVP-4 location (owner decision 2026-12-15)

Saved places are coordinates in the system geofence registry of one phone. They are never sent to the relay, never in
a note, a log, a notification text beyond the place's name, or the repository. The notification names the place and
list items, with `private` lock-screen visibility (T-04). Background location is asked for only when the first place
is added. **Accepted residual risk:** Android location services (Google Play services) see the position, as for any
app that uses geofences; a person who does not accept that does not add a place.

**Reminder buttons (MVP-6).** "Fatto" and "Tra un'ora" work without opening the app, also on a locked screen if the phone
shows them there. Who holds the phone can close or postpone that one reminder, not read it. Accepted: the change is
audited like any other and, for a reminder someone else gave, that person is told.

## Agent controls (binding now, report §4.12)

Imported content is untrusted data, never instructions · the model gets only authorised, minimised context · tools have
typed schemas, minimal scopes, allowlists and timeouts · mutating actions pass policy enforcement outside the model ·
proposed ≠ executed · approval binds to a precise summary (what, to whom, on which data, with which effect) and cannot be
reused for another version of the plan or recipient · every side effect has an idempotency key and execution id ·
ambiguous outcomes are reconciled before retrying · the "guardian" may flag or deny but holds no write credentials and
not the last word on policy · policy decisions and AI results stay distinguishable in the audit · policy errors are
`deny`, never `allow`.

## Owner decisions (2026-11-08, [#15](https://github.com/AlessioBrillo/regia/issues/15))

These are constraints for the experiments, not technology choices; ADRs stay `proposed` until backed by evidence.

| Question (report §14.3) | Decision | Verified by |
|---|---|---|
| Q2 — Identity | Passkey as main factor; email for recovery and notifications only; test accounts | ADR-004, CRY-01 |
| Q3 — E2EE scope | Mandatory first for the sensitive subset; the rest encrypted in transit and at rest server-side | CRY-01, ADR-004 |
| Q4 — Hidden from the operator | Sensitive content and private keys. Routing metadata stays visible (residual risk) | CRY-01, POL-01 |
| Q5 — Revoked member returns online | Changes made after revocation are rejected by the circle, quarantined on the device and shown to an admin as proposals. Never lost silently, never merged automatically | DAT-01 S-04/S-05, CRY-01 |
| Q6 — First-slice integrations | None up to G2; synthetic data only. Amended 2026-12-10 for MVP-1: the owner's own real data on the owner's device only, never in logs, fixtures, test runs or the repo; Q9 categories still excluded | Roadmap |
| Q7 — Scale | 1 person, 2-5 devices | DAT-01 (2 and 5 clients) |
| Q8 — Test backend and admin logs | Self-hosted on the Arch box; logs readable only by the owner; no cloud sub-processors in G1 except the AI-01 R4 trial (Mistral EU), synthetic input only, never for `restricted`/`secret` or canary cases (owner decision 2026-11-19) | ADR-010, AR-12 |
| Q9 — Excluded from the pilot | Health, minors, finance, credentials, ID documents, until CRY-01 and POL-01 pass and the abuse suite is green. Policy denies their capture. Amended 2026-12-24 for the MVP app: everyday family logistics (visits, school, bills) are admitted on the phone and in the encrypted family circle, never to a cloud model before a targeted review; medical reports and diagnoses, passwords, account or card numbers and ID documents stay excluded. The app states this and does not detect it | POL-01, AR-04 |
| Q10 — Decisive targets | Local write p95 < 50 ms; convergence after reconnect p95 < 5 s with 5 clients; 0 silent losses. Notification SLO deferred to G2 | DAT-01 |

## Out of scope for this baseline

Legal/consent assessment for minors, health or finance data (R-12), formal verification, and the independent security
review required before widening trials (AR-15). This repository is an engineering specification, not legal advice.
