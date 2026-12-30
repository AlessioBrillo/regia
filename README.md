# Regìa

**A local-first assistant for everyday life, with a person in control.**

Capture a note. Review what Regìa proposes. Decide what gets saved or scheduled.

> **Project status:** Gate G1 (compared foundations) is in progress; G0 is closed. The Android app has its first
> product slice, but daily use and the 14-day external trial are not yet validated. Regìa is not production software,
> and this repository makes no data-protection guarantee. See the [roadmap](docs/roadmap.md) and the
> [product hypothesis](docs/product/hypothesis.md).

## Android app preview

These emulator previews use synthetic entries. They illustrate the app UI, not a production release or a device
compatibility claim.

<p align="center">
  <img src="docs/images/android-home.png" width="360" alt="Regìa Android home screen with a synthetic reminder for tomorrow." />
</p>

<p align="center">
  <img src="docs/images/android-shopping.png" width="360" alt="Regìa Android shopping list with synthetic milk and bread entries." />
</p>

## What exists today

- **Android app:** capture a note by typing or dictation, review and confirm rule-based reminder proposals, and
  manage shopping lists with optional habit suggestions. The app also contains family, photo, and backup flows;
  their limits and platform status are documented in the [mobile guide](apps/mobile/README.md).
- **A governed core:** typed domain data, provenance, deterministic assistance, an on-device application facade, and
  content-free audit.
- **Family protocol and relay:** code for signed, sealed operations and a ciphertext-only relay. Deployment and
  outside-family trials are still pending.
- **Experiments:** reproducible investigations under `spikes/`; these are not runtime dependencies of `core/`.

The product hypothesis is unvalidated. The assistant proposes; it does not authorize or act without a person's
confirmation. AI providers, sync strategy, and other architecture choices remain open where their ADRs say so.

## How the pieces fit

```mermaid
flowchart TD
    subgraph mobile["Android client · MVP-1 trial"]
        ui["Flutter app"] --> ffi["regia-mobile<br/>Rust C ABI"]
    end

    subgraph core["Shared Rust core"]
        ffi --> app["regia-app<br/>application facade"]
        app --> domain["regia-domain<br/>typed data and provenance"]
        app --> assist["regia-assist<br/>R0 rules and proposals"]
        app --> store["SQLite<br/>on-device store"]
        app --> share["regia-share<br/>family protocol"]
    end

    share --> relay["regia-relay<br/>ciphertext-only relay"]

    subgraph experiments["Separate experiments"]
        spikes["spikes/<br/>not core runtime dependencies"]
    end
```

The client and family components are trials, not claims of a completed platform. See the
[ADR index](docs/adr/README.md) for decisions, evidence, and open questions.

## Principles

1. **The agent is not an authority.** Deterministic code and the person govern actions.
2. **Provenance is first-class.** Each extracted fact carries a source or an explicit reason for having none.
3. **Policy denies by default.** An error is never mapped to `allow`.
4. **Derived data has a lifecycle.** Caches, snippets, and other derived data follow the policy of their sources.
5. **Evidence before claims.** Thresholds are targets until measured with a documented protocol.

## Repository map

| Path | Purpose |
|---|---|
| [`apps/mobile`](apps/mobile) | Flutter Android client and Rust FFI; iOS is not yet built or tested |
| [`core/domain`](core/domain) | `regia-domain`: typed IDs, labels, provenance, objects, and audit |
| [`core/assist`](core/assist) | `regia-assist`: normalisation, R0 rules, validation, and proposals |
| [`core/app`](core/app) | `regia-app`: application facade, SQLite store, and governed operations |
| [`core/share`](core/share) | `regia-share`: family protocol, sealed operations, and relay client |
| [`backend/relay`](backend/relay) | `regia-relay`: blind relay for ciphertext and membership |
| [`spikes`](spikes) | Throwaway experiment code; never a dependency of `core/` |
| [`docs/roadmap.md`](docs/roadmap.md) | Gates, work packages, and current project status |
| [`docs/adr`](docs/adr/README.md) | Architecture Decision Records and their status |
| [`docs/requirements`](docs/requirements/architecture-requirements.md) | Architecture requirements AR-01..AR-18 |
| [`docs/threat-model`](docs/threat-model/README.md) | Threat model baseline |
| [`docs/handbook`](docs/handbook/README.md) | Collaborator onboarding, handoff, and task guides |

## Build and test

From the repository root:

```sh
ci-local                 # Full project gate; requires Docker
cargo test --workspace   # Rust workspace tests
just --list              # Available helper commands
```

For the mobile client, run these from `apps/mobile/`:

```sh
flutter analyze
flutter test
```

The full gate is defined in [`.woodpecker/ci.yml`](.woodpecker/ci.yml). See
[`CONTRIBUTING.md`](CONTRIBUTING.md) for the workflow, signed commits, and sign-off requirements.

## Contributing

Start with [`CONTRIBUTING.md`](CONTRIBUTING.md) and the
[collaborator handbook](docs/handbook/README.md). Use synthetic data in issues, pull requests, fixtures, and tests.
Architecture decisions that are still open change only through an accepted ADR backed by an experiment.

## Security and support

- Report vulnerabilities privately using [`SECURITY.md`](SECURITY.md).
- For other help, see [`SUPPORT.md`](SUPPORT.md).
- Follow the [`Code of Conduct`](CODE_OF_CONDUCT.md).

## License

Apache-2.0. See [`LICENSE`](LICENSE).
