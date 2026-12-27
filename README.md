# Regìa

> A local-first, privacy-preserving, governed AI operations layer: say or type anything, and it is captured, sourced,
> filed into the right area and findable again, for people, families and, later, organisations.

**Status: Gate G1 (compared foundations) in progress; G0 closed. The Android app (MVP-1..10: reminders that repeat, shopping with habits, end-to-end encrypted family circle, background sync, shop notices, one sentence read as several parts, encrypted backup) is built and not yet used daily; MVP-11 is in progress; the direction is a consumer product ([hypothesis](docs/product/hypothesis.md)).** Nothing here is production software and no
data-protection guarantee is made yet. See the [roadmap](docs/roadmap.md).

Regìa combines things that are individually tractable but hard to integrate: personal data shared across circles,
offline operation, multi-device sync, confidentiality and revocation, multimodal capture, local and remote language
models, durable agent workflows, external connectors and an audit trail people can read.

## Binding principles

These are decided; everything else is a hypothesis to be proven by a reproducible experiment and recorded as an
[ADR](docs/adr/).

1. **The agent is not an authority.** The model proposes; deterministic code outside the model authorizes and executes.
2. **Provenance is first-class data.** Every extracted fact carries a source, or an explicit reason why it has none.
3. **Policy is deny-by-default** and evaluated outside the model. An error is never an `allow`.
4. **End-to-end architecture first.** The MVP is one real vertical slice of the platform, not a throwaway demo.
5. **Derived data has a lifecycle.** Embeddings, snippets, caches and temporary files follow the same policy as sources.
6. **Thresholds are targets, not claims** until measured with a documented protocol.

## Repository map

| Path | Purpose |
|---|---|
| [`core/domain`](core/domain) | `regia-domain`: typed IDs, labels, provenance, objects and content-free audit |
| [`core/assist`](core/assist) | `regia-assist`: note normalisation (`norm-1`), R0 rules, validation and the due date proposed for a person to confirm |
| [`core/app`](core/app) | `regia-app`: MVP-1 facade (capture, confirm, cancel, complete, reminders, content-free audit) over an on-device store |
| [`spikes`](spikes) | Throwaway experiment code (DAT-01, AI-01, VOX-01, CRY-01); never a dependency of `core/`. Closed ones are at the tag `archive/spikes-2026-12` |
| [`docs/handbook`](docs/handbook) | Collaborator onboarding, handoff protocol, human-eval rubric, ready-to-run task cards |
| [`docs/adr`](docs/adr) | Architecture Decision Records (ADR-001..012; ADR-002, 003, 004, 008 and 010 accepted as trials; 001 and 012 in trial but not ratified; 005, 006, 007 and 011 deferred; 009 waits for AI-01) |
| [`docs/requirements`](docs/requirements/architecture-requirements.md) | Architecture requirements AR-01..AR-18 |
| [`docs/risk-register.md`](docs/risk-register.md) | Risks R-01..R-30 |
| [`docs/threat-model`](docs/threat-model/README.md) | Threat model baseline |
| [`docs/experiments`](docs/experiments/TEMPLATE.md) | Experiment card template and scoring weights |
| [`docs/vision`](docs/vision/technical-report-v1.0.it.md) | Original technical report v1.0 (Italian) |

## Development

```sh
ci-local          # full gate (needs Docker); exit 0 = green
cargo test --workspace
git config core.hooksPath .githooks   # reject unsigned / non-noreply commits before push
just --list       # helper commands; see docs/handbook/
```

All commits must be GPG-signed and carry a `Signed-off-by` line; see [CONTRIBUTING.md](CONTRIBUTING.md).

## Security

Please report vulnerabilities privately; see [SECURITY.md](SECURITY.md).

## License

Apache-2.0, see [LICENSE](LICENSE).
