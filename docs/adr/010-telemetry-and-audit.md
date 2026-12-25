# ADR-010 — Telemetry and audit

- Status: accepted (trial, 2026-12-25)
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

**Trial** (owner decision 2026-12-25): alternative B, without a telemetry backend. The audit stays on the phone, and in the
sealed backup the person makes, and holds no content; the app sends no telemetry; the relay logs nothing about a request. What a tester reports is numbers and
choices. The operator learns the health of the relay from `GET /health`, which answers with a status alone: 200, or 503
when the database does not answer or the last daily copy failed. No count, no circle, no time leaves the relay.

Constraint: audit access is itself authorized and auditable. On one phone the person who holds it is the reader.

## Evidence

The minimal, content-free record shape is defined in
[`core/domain/src/audit.rs`](../../core/domain/src/audit.rs): actor, action, target circle, decision, approver (when an
approval was given), policy version, result and source references only. The demo verifier scopes audit and reminder
records to the declared circle and re-applies the approver rule after deserialisation; the read-only
[`inspect` views](../../core/domain/src/synthetic/inspect.rs) render identifiers, times and counts without content.
This is evidence for AR-04, AR-07 and AR-12 at the domain/demo level only. No storage, retention, access-control or
telemetry-backend claim follows from the shape or the views.

The health check has a test (a failed copy, a flood of strangers) and was tried on the real container on 2026-12-25
([#147](https://github.com/AlessioBrillo/regia/pull/147)); no public server exists yet.

## Consequences

A defect on a phone is known only if the person reports it. This is accepted for a trial with a few people.

## Migration / rollback

Nothing to migrate: OpenTelemetry (A) can be added later, with redaction by default and a new decision.

## Residual risks

A crash or a lost reminder nobody notices stays unknown. The reverse proxy could log addresses: HT-12 checks that it does
not. Audit retention on the phone has no limit yet.

## Conditions to reopen

A hosted service for outside families, a second person who reads an audit, or a defect in the trial that could not be
understood without telemetry.
