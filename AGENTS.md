# AGENTS.md

Instructions for AI coding agents (and humans) working in this repository.

## What this is

Regìa: local-first, governed AI operations layer. Read [`README.md`](README.md) for the binding principles and
[`docs/vision/technical-report-v1.0.it.md`](docs/vision/technical-report-v1.0.it.md) (Italian) for the source report.
Section numbers (§) below refer to that report.

## Knowledge graph

[`graphify-out/`](graphify-out/GRAPH_REPORT.md) is a tracked graph of the code and docs. Consult it before reading
or searching the repository widely: `graphify query "<question>"`, or `graphify def|callers|callees|importers|tests|outline NAME`.
Then read only the files and lines it points to. It is a map, not the truth: `INFERRED` edges can be wrong, and the
source wins. After changing code, run `graphify update .` (no LLM) and commit the graph with the change; after larger
doc changes, run `/graphify . --update`.

## Rules

- Do not ratify an open decision in code. Sync engine, MLS, Temporal, policy engine (ADR-005), client framework and AI providers
  are open (§14.2); they change only through an accepted ADR backed by an experiment (§7.3).
  Owner exception (2026-12-10, MVP-1 in [`docs/roadmap.md`](docs/roadmap.md)): the client in `apps/mobile` *is* the
  reduced CL-01 run of ADR-012 (Flutter trial). Flutter stays confined to `apps/mobile`; `core/` never depends on it.
- Never implement cryptographic primitives. Use maintained, reviewed libraries (§4.5).
- Policy errors are `deny`. Never map an error to `allow`.
- No personal data in logs, traces, fixtures, prompts, test runs or the repository. Datasets are synthetic. The only
  real data allowed is the owner's own, on the owner's device, inside the MVP-1 app (roadmap, 2026-12-10).
- Every extracted fact needs provenance or an explicit reason (AR-06).
- Keep changes small. One logical change per commit, Conventional Commits, `Signed-off-by` (`git commit -s`).
- Commits are GPG-signed by the machine's default git config. Never override `user.*`, `commit.gpgsign` or
  `gpg.*` locally and never use `--no-verify` / `--no-gpg-sign`.

## CI gate

GitHub Actions is **not** the gate. The gate is `.woodpecker/ci.yml` (fmt, clippy, tests, docs build, Flutter analyze and tests, `cargo deny`,
gitleaks, markdownlint, typos).

- **Local, no server:** `ci-local` from the repo root (Docker running). Exit 0 = green. It runs on a copy of the
  working tree; never run `woodpecker-cli exec` directly on the checkout.
- **Server:** push the branch and watch the `ci/woodpecker/pr/ci` check (`gh pr checks <n> --watch`).
- Before declaring a task done: gate green on the final tree. If it fails, report the failing step and log excerpt.

## Layout

`core/domain` (crate `regia-domain`) · `core/assist` (crate `regia-assist`: `norm-1`, R0, due-date proposal) ·
`core/app` (crate `regia-app`: the MVP-1 facade the phone app calls) · `core/share` (crate `regia-share`: the MVP-3 family
protocol, sealed operations and relay client) · `backend/relay` (crate `regia-relay`: the blind relay, ciphertext only) ·
`docs/adr` · `docs/requirements` · `docs/risk-register.md` · `docs/threat-model` · `docs/experiments` · `docs/handbook` ·
`docs/roadmap.md` · `spikes/` (throwaway experiment code, never a dependency of `core/`; closed ones are at the tag
`archive/spikes-2026-12`). `apps/mobile` (the MVP-1
Flutter client, ADR-012 trial; `apps/mobile/rust` is the only crate allowed `unsafe`, on two FFI functions). `schemas/`, `evals/` do not exist yet by design.
