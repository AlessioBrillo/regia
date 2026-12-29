# Risk register

Source: technical report v1.0 §11. Probability and impact are initial estimates; review at every gate.

| ID | Risk | Prob. | Impact | Early indicator | Mitigation / decision | ADR |
|---|---|---|---|---|---|---|
| R-01 | CRDT + SQL + E2EE complexity becomes unsustainable | High | Critical | Diverging indexes, odd merges, manual recovery | Spike before consolidating; one source of truth per object | 002, 003 |
| R-02 | Member removal does not cover offline devices and historical copies | Med-high | Critical | Persistent access after revocation; ambiguity on historical data | Threat model and CRY tests; define exact revocation scope | 004 |
| R-03 | Policy applied differently by agent, UI, sync and search | High | Critical | An endpoint or snippet fails the circle test | Single policy contract; end-to-end negative tests; deny-by-default | 005 |
| R-04 | An LLM invents or turns an extraction into a fact | High | High | Deadlines/participants without source | Per-field provenance, deterministic validation, review of critical fields | 008 |
| R-05 | Prompt injection triggers an external action | Med-high | Critical | Tool call derived from unverified email/PDF | Data/instruction separation, minimal scopes, approval, red-team, no direct model execution | 005, 008 |
| R-06 | Retry duplicates a send or remote mutation | Medium | High | Duplicates after timeout | Idempotency keys, outbox, `outcome_unknown`, reconciliation | 007 |
| R-07 | AI provider changes quality or behaviour | High | Med-high | Eval regression or more abstentions | Versioning, periodic evals, fallback, multi-provider routing | 008, 009 |
| R-08 | Fragmented on-device support | High | High | Feature available on few devices | Real device matrix, adapters, declared fallback | 009, 012 |
| R-09 | E2EE prevents planned query/AI capabilities | High | High | Cloud requests need unauthorized plaintext | Data-flow mapping per task; minimization; specific consent | 004, 011 |
| R-10 | MVP integrates every module before validating foundations | High | High | Many incomplete modules, no reliable end-to-end | One real vertical slice; target architecture kept in design | 001 |
| R-11 | Telemetry contains personal data | Medium | High | Prompts or titles in logs/traces | Redaction by default, log tests, access control, short retention | 010 |
| R-12 | Legal/consent risks underestimated in pilots | Medium | High | Minors'/health data shared without process | Since 2026-12-24 everyday logistics (a visit, a school run, a bill) are admitted on the phone and in the encrypted family circle, and may reveal health, minors or money by themselves: no cloud model reads them before a targeted review, and external families wait for it. Pilot protocol, minimization, notices, professional review when needed | — |
| R-13 | Vision SLOs/thresholds unrealistic or unmeasured | Med-high | Med-high | No baseline or metric definition | Formal measurement protocol; recalibrate before claiming support | — |
| R-14 | The graph becomes an unevolvable universal schema | Medium | High | Many generic types, special-case queries | Bounded contexts, explicit types, versioned schema, real use cases | 001, 002 |
| R-15 | Unofficial integrations or over-broad scopes | Medium | High | Tokens with unnecessary permissions; fragile APIs | Official channels, minimal scopes, sandbox, expiry, terms review | — |
| R-16 | An object is filed in the wrong area | Medium | Medium | Findable only in the wrong view; silent re-filing | Area is proposed with evidence and confirmed by the user; misfiling rate measured in AI-01 increment 2 | 008 |
| R-17 | Voice capture leaks or is wrongly transcribed | Medium | High | Audio or transcript outside the device; wrong text acted on | Local offline STT only (`--network none`), transcript is the auditable intermediate, audio treated as sensitive derived data, WER measured in VOX-01 | 009 |
| R-18 | Cloud model provider receives sensitive input | Low | High | Non-synthetic or restricted input reaches R4 | Router blocks canary, `restricted` and `secret` from any cloud runtime; synthetic input only; key from the environment | 008, 009 |
| R-19 | Dependency advisories are ignored | Medium | Medium | chrono unmaintained advisories ignored in `deny.toml` | Documented ignore with no safe upgrade; re-check at each gate | — |
| R-20 | A tester loses their data | Medium | Medium | Phone changed, app reinstalled, store reported as damaged | Since MVP-5b: encrypted backup the person saves (button at the top, nudge after 14 days without one); `allowBackup` stays off on purpose; restore tested end to end in `core/app/tests/backup.rs` | 002 |
| R-21 | A tester enters an excluded category | Medium | High | Reports, diagnoses, passwords, account or card numbers or ID documents appear in a note | Onboarding says what may and may not be written before first use; data leaves the phone only encrypted, for the family; the feedback form asks for no content | — |
| R-22 | A habit nudge is taken for a confirmed reminder | Medium | Medium | A tester expects a purchase to be "reminded" without having confirmed it | A nudge is worded as a proposal with its evidence, never as a reminder; nothing is added to a list without the person's choice; measured in HT-11 | — |
| R-23 | The relay delays, drops or reorders shared operations | Low | Medium | A list differs between two phones | Self-hosted relay; signed and encrypted operations; last sync shown in the app; snapshot on membership change; daily copies whose restore makes the admin's phone publish the state again (`core/app/tests/family.rs`) | 003, 006 |
| R-24 | A member's device keys are extracted from the phone | Low | High | Rooted or forensically imaged device | App-private storage, `allowBackup` off; remove the member and join again; platform keystore when the trial is reopened | 004 |
| R-25 | A removed member keeps what was already shared | High | Medium | Expectation that removal erases their copy | Stated in the app before sharing and on removal: removal stops future access only | 004 |
| R-26 | A stranger joins with an intercepted invite code | Low | High | An unexpected pending device | Single-use expiring invite; the admin compares the verification code before approving | 004 |
| R-27 | Background sync or geofences drain the battery or are killed by the phone's power saving | Medium | Medium | A reminder or shop notice does not arrive with the app closed | Periodic job at the 15-minute minimum, network constraint, system geofences (no polling); HT-14 measures arrival and battery; the app says what to allow | — |
| R-28 | Saved places reveal where a person shops or lives | Low | Medium | Phone lost or inspected | Coordinates only on the device, never synced or logged; at most 5; deleting a place removes its geofence; location asked only when the first place is added | — |
| R-29 | The recovery code of the backup is lost or leaked | Medium | High | A backup file that no code opens; or a code in a shared note or photo | Shown once, never stored by the app; the person must type it back before a backup is allowed; a new code can be made any time; the file alone reveals nothing (`age` post-quantum); the code is a key, so the app says to keep it like a password | — |
| R-30 | A person sends a note to a chat app without realising that it leaves the encryption | Medium | Medium | A tester is surprised that a chat provider or a wrong contact has the text | One note at a time, always started by the person; the action itself says that the text leaves Regìa's encryption; asked in HT-11 | — |
| R-31 | The phone of who manages the family is lost, or the second manager abuses the role | Medium | High | Nobody can invite or remove; or a member is removed unasked | Two managers at most, each able to replace the other's phone; the app asks for a second one and says what the role can do; every member list is signed by a known manager (ADR-004, `core/app/tests/family.rs`) | 004 |
| R-32 | Something deleted by mistake is gone, or something deleted is still there | Medium | Medium | A note missing after a month; text found in an old backup | A bin of 30 days; then text, source and index are overwritten on every phone that had it; the app says that backups already saved keep it | 002, 004 |
| R-33 | The APK signing key is lost | Medium | High | An update that does not install over the old app; a tester must uninstall and restore | A copy of the keystore and its password in the owner's password manager (MVP-12 step 1); the encrypted backup restores the notes | 012 |

## Real data gate (report §11.1)

Move from synthetic or anonymised data, to the founder's own real data, to a limited circle of informed participants.
Each extension to minors, health, finance or other high-impact data needs a targeted review. This repository is an
engineering specification, not legal advice.
