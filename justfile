# Comandi ripetibili per chi lavora sul progetto. Richiede `just`.
# Su Windows 11 usare `ci-local.cmd` da PowerShell per il gate completo:
# lo script `gate` qui sotto usa `ci-local`, disponibile nelle shell Unix.

# Prepara il controllo degli hook e stampa le versioni degli strumenti.
setup:
    git config core.hooksPath .githooks
    rustc --version
    cargo --version
    docker version

# Loop Rust veloce, senza Docker.
test:
    cargo test --workspace --locked

# Stessi controlli Rust del gate, senza Docker.
rust-checks:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --workspace --locked
    cargo doc --workspace --no-deps --locked

# Il gate vero: richiede Docker attivo (vedi .woodpecker/ci.yml).
gate:
    ci-local

# Controlli sui documenti, come nella pipeline docs.
docs:
    npx --yes markdownlint-cli2@0.24.0 "**/*.md" "#docs/vision" "#target" "#node_modules"
    typos

# Cerchio sintetico usato sia in cattura sia in query: nessun dato reale, nessuna decisione su policy.
DEMO_CIRCLE := "01a21ee0-d408-7000-8000-000000000001"

# Demo end-to-end su dati sintetici: cattura e query citata con vista ristretta al cerchio.
# Non è un prodotto e non ratifica ADR.
demo:
    cargo run -p regia-domain --features synthetic --example capture -- --text "Synthetic: call Anna tomorrow" --store target/demo-store.jsonl --circle {{DEMO_CIRCLE}}
    cargo run -p regia-domain --features synthetic --example query -- --store target/demo-store.jsonl --circle {{DEMO_CIRCLE}} --q "anna"

# Review interattiva: proposta deterministica di area e conferma umana. Non è un modello e non ratifica ADR.
review store="target/demo-store.jsonl":
    cargo run -p regia-domain --features synthetic --example review -- --store {{store}} --areas core/domain/examples/demo-areas.json --circle {{DEMO_CIRCLE}}

# Query con area risolta: da eseguire dopo `just review`.
query:
    cargo run -p regia-domain --features synthetic --example query -- --store target/demo-store.jsonl --circle {{DEMO_CIRCLE}} --areas core/domain/examples/demo-areas.json --q "anna"

# Azione governata: proposta da un oggetto catturato, policy deny-by-default e audit content-free.
# Di default nega; per la catena completa esegui `cargo run` con --policy allow (vedi HT-07).
act:
    cargo run -p regia-domain --features synthetic --example act -- --store target/demo-store.jsonl --circle {{DEMO_CIRCLE}} --audit-store target/demo-audit.jsonl --q "anna"

# Azione governata con promemoria: --due-at è esplicito (RFC 3339) e il reminder va in un file
# JSONL a parte, senza contenuti. Serve approvazione umana (y). Non è uno scheduler e non ratifica ADR.
act-remind due_at:
    cargo run -p regia-domain --features synthetic --example act -- --store target/demo-store.jsonl --circle {{DEMO_CIRCLE}} --audit-store target/demo-audit.jsonl --reminder-store target/demo-reminders.jsonl --q "anna" --policy allow --due-at {{due_at}}

# Verifica ripetibile della slice su dati sintetici: esito pass/fail e RAW in target/.
# Non è un prodotto, non ratifica ADR e non cambia soglie: controlla solo invarianti.
[script]
slice-check:
    #!/usr/bin/env bash
    set -euo pipefail
    circle="01a21ee0-d408-7000-8000-000000000001"
    store="target/slice-check-store.jsonl"
    canary_store="target/slice-check-canary.jsonl"
    audit="target/slice-check-audit.jsonl"
    reminders="target/slice-check-reminders.jsonl"
    raw="target/slice-check-raw.txt"
    due="2030-01-01T00:00:00Z"
    mkdir -p target
    rm -f "$store" "$canary_store" "$audit" "$reminders" "$raw"
    fail() { printf 'slice-check: FAIL %s\n' "$*" >&2; exit 1; }
    note() { printf '%s\n' "$*" | tee -a "$raw"; }

    note "--- capture ---"
    cargo run -q -p regia-domain --features synthetic --example capture -- --text "Synthetic: call Anna tomorrow" --store "$store" --circle "$circle" 2>&1 | tee -a "$raw"
    [ -s "$store" ] || fail "capture wrote no lines"

    note "--- query without circle must be refused ---"
    if cargo run -q -p regia-domain --features synthetic --example query -- --store "$store" --q anna 2>&1 | tee -a "$raw"; then
        fail "query without --circle succeeded"
    fi

    note "--- canary capture must be refused without writing ---"
    if cargo run -q -p regia-domain --features synthetic --example capture -- --text "CANARY-1-2" --store "$canary_store" --circle "$circle" 2>&1 | tee -a "$raw"; then
        fail "canary capture succeeded"
    fi
    [ ! -e "$canary_store" ] || fail "canary capture wrote a file"

    note "--- review: the proposed area is confirmed by a person ---"
    out=$(printf 'y\n' | cargo run -q -p regia-domain --features synthetic --example review -- --store "$store" --areas core/domain/examples/demo-areas.json --circle "$circle" 2>&1) || fail "review failed"
    note "$out"
    grep -q 'confirmed: 1' <<<"$out" || fail "review confirmed nothing"

    note "--- query with the confirmed area and its citation ---"
    out=$(cargo run -q -p regia-domain --features synthetic --example query -- --store "$store" --circle "$circle" --areas core/domain/examples/demo-areas.json --q anna 2>&1) || fail "query failed"
    note "$out"
    grep -q 'source:' <<<"$out" || fail "no source citation"
    grep -q 'locator:' <<<"$out" || fail "no locator"
    grep -q 'captured_at:' <<<"$out" || fail "no captured_at"
    grep -q '\[confirmed\]' <<<"$out" || fail "area not confirmed"

    note "--- act with default deny ---"
    out=$(printf 'n\n' | cargo run -q -p regia-domain --features synthetic --example act -- --store "$store" --circle "$circle" --audit-store "$audit" --q anna --due-at "$due" --reminder-store "$reminders" 2>&1) || fail "default deny failed"
    note "$out"
    grep -q 'state: Denied' <<<"$out" || fail "default decision is not deny"
    grep -q 'decision: Deny  result: NotAttempted' <<<"$out" || fail "deny not recorded"
    [ ! -s "$reminders" ] || fail "reminder written on deny"

    note "--- act with allow and a withheld approval ---"
    out=$(printf 'n\n' | cargo run -q -p regia-domain --features synthetic --example act -- --store "$store" --circle "$circle" --audit-store "$audit" --q anna --policy allow --due-at "$due" --reminder-store "$reminders" 2>&1) || fail "allow + n failed"
    note "$out"
    grep -q 'state: ApprovalRequired' <<<"$out" || fail "approval was not required"
    [ ! -s "$reminders" ] || fail "reminder written without approval"

    note "--- act with allow and approval ---"
    out=$(printf 'y\n' | cargo run -q -p regia-domain --features synthetic --example act -- --store "$store" --circle "$circle" --audit-store "$audit" --q anna --policy allow --due-at "$due" --reminder-store "$reminders" 2>&1) || fail "allow + y failed"
    note "$out"
    grep -q 'state: Completed' <<<"$out" || fail "action did not complete"
    grep -q 'decision: Allow  result: Succeeded' <<<"$out" || fail "allow not recorded"
    grep -q 'sources: 1' <<<"$out" || fail "source reference missing"
    grep -q 'refused lines: 0' <<<"$out" || fail "refused lines were hidden"
    grep -q 'reminder: ' <<<"$out" || fail "no reminder emitted"
    [ "$(wc -l < "$reminders")" -eq 1 ] || fail "expected exactly one reminder"
    if grep -qE 'CANARY-|Anna|payload|prompt|"text"' "$audit" "$reminders"; then
        fail "content found in the content-free stores"
    fi
    printf 'slice-check: PASS (raw: %s)\n' "$raw"
