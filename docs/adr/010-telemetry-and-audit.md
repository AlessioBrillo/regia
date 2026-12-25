# ADR-010 — Telemetry and audit

- Status: proposed (in trial since 2026-12-10, not ratified)
- Date: 2026-11-07
- Owner: Principal Engineer (area owners per [GOVERNANCE](../../GOVERNANCE.md))
- Requirements: AR-12, R-11

## Context

OpenTelemetry is the candidate for correlating traces, metrics and logs, configured so personal payloads never become telemetry. Audit records decisions, sources, actor, policy version and result with minimization (report §4.12).

## Alternatives considered

A. OpenTelemetry with redaction by default.
B. Custom event log only.

## Evaluation method

Log and trace leak tests (no text, names, documents, prompts, tokens); pseudonymous rotating identifiers; access control and retention of audit data.

## Decision

**Pending.** Not ratified before the evaluation above produces reproducible evidence (report §14.2).

**In trial, MVP-1 to MVP-9:** the audit stays on the phone and holds no content; there is no telemetry, and the relay logs
nothing about a request. What a tester reports is numbers and choices.
MVP-10 adds the health of the relay (2026-12-25): `GET /health` answers with a status alone, 200 or 503 when the
database does not answer or the last daily copy failed. No count, no circle, no time leaves the relay.

Constraint: audit access is itself authorized and auditable.

## Evidence

The minimal, content-free record shape is defined in
[`core/domain/src/audit.rs`](../../core/domain/src/audit.rs): actor, action, target circle, decision, approver (when an
approval was given), policy version, result and source references only. The demo verifier scopes audit and reminder
records to the declared circle and re-applies the approver rule after deserialisation; the read-only
[`inspect` views](../../core/domain/src/synthetic/inspect.rs) render identifiers, times and counts without content.
This is evidence for AR-04, AR-07 and AR-12 at the domain/demo level only. No storage, retention, access-control or
telemetry-backend claim follows from the shape or the views; the decision remains pending.

## Consequences

To be filled when the decision is taken.

## Migration / rollback

To be filled when the decision is taken.

## Residual risks

To be filled when the decision is taken.

## Conditions to reopen

Not decided yet. It is settled in the vertical slice, with
retention and access rules. A hosted relay for external families reopens it: running a service needs some measure of
its health.
