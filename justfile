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
    cargo clippy --workspace --all-targets --features regia-domain/synthetic --locked -- -D warnings
    cargo test --workspace --locked
    cargo test -p regia-domain --features synthetic --locked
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
# Proprietario demo dei reminder: coincide con il --principal predefinito di `act`.
DEMO_OWNER := "01a21ee0-d408-7000-8000-000000000002"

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

# Verifica dello store catturato, prima che esista una decisione di policy:
# audit e reminder non sono ancora prodotti e riportano SKIP, non FAIL.
verify-store store="target/demo-store.jsonl":
    cargo run -p regia-domain --features synthetic --example verify -- --store {{store}} --circle {{DEMO_CIRCLE}} --raw target/verify-store-raw.txt

# Verifica completa degli store prodotti dalla slice: audit e reminder devono esistere.
# Non scrive sugli store; il RAW del report va in target/, fuori dal repo.
verify store="target/demo-store.jsonl" audit="target/demo-audit.jsonl" reminder="target/demo-reminders.jsonl":
    cargo run -p regia-domain --features synthetic --example verify -- --store {{store}} --circle {{DEMO_CIRCLE}} --audit-store {{audit}} --reminder-store {{reminder}} --raw target/verify-raw.txt

# Vista read-only dell'audit della cerchia demo: nessuna scrittura, nessun contenuto.
audit store="target/demo-audit.jsonl":
    cargo run -p regia-domain --features synthetic --example audit -- --audit-store {{store}} --circle {{DEMO_CIRCLE}}

# Vista read-only dei reminder della cerchia e del proprietario demo: nessuna scrittura.
# Per un istante riproducibile passare --now a `cargo run` diretto.
reminders store="target/demo-reminders.jsonl":
    cargo run -p regia-domain --features synthetic --example reminders -- --reminder-store {{store}} --circle {{DEMO_CIRCLE}} --owner {{DEMO_OWNER}}

# Entry point della slice: esegue la parte non interattiva e stampa i passi che richiedono una persona.
# Nessun auto-approve. Gli store sono in append: per una corsa pulita passa un tag nuovo (per esempio `just slice 2`),
# così non serve cancellare file con comandi shell-specific.
slice tag="1":
    cargo run -p regia-domain --features synthetic --example capture -- --text "Synthetic: call Anna tomorrow" --store target/slice-{{tag}}-store.jsonl --circle {{DEMO_CIRCLE}}
    cargo run -p regia-domain --features synthetic --example query -- --store target/slice-{{tag}}-store.jsonl --circle {{DEMO_CIRCLE}} --q "anna"
    just verify-store target/slice-{{tag}}-store.jsonl
    @echo "Passi interattivi rimasti (in ordine), con lo stesso tag {{tag}}:"
    @echo "  just review target/slice-{{tag}}-store.jsonl"
    @echo "  cargo run -p regia-domain --features synthetic --example query -- --store target/slice-{{tag}}-store.jsonl --circle {{DEMO_CIRCLE}} --areas core/domain/examples/demo-areas.json --q anna"
    @echo "  cargo run -p regia-domain --features synthetic --example act -- --store target/slice-{{tag}}-store.jsonl --circle {{DEMO_CIRCLE}} --audit-store target/slice-{{tag}}-audit.jsonl --reminder-store target/slice-{{tag}}-reminders.jsonl --q anna --policy allow --due-at 2027-01-01T00:00:00Z"
    @echo "  (sostituire la data con un istante futuro in formato RFC 3339)"
    @echo "  just verify target/slice-{{tag}}-store.jsonl target/slice-{{tag}}-audit.jsonl target/slice-{{tag}}-reminders.jsonl"
    @echo "  just audit target/slice-{{tag}}-audit.jsonl"
    @echo "  just reminders target/slice-{{tag}}-reminders.jsonl"

# Verifica ripetibile della slice su dati sintetici: esito pass/fail e RAW in target/.
# Cross-platform: chiama l'integration test, senza bash né cargo annidato.
# Non è un prodotto, non ratifica ADR e non cambia soglie: controlla solo invarianti.
slice-check:
    cargo test -p regia-domain --features synthetic --test slice_check -- --nocapture

# Voce -> slice: trascrive un wav (16 kHz mono) con STT locale offline, poi lo cattura con la citazione temporale.
# Richiede `spikes/vox01/scripts/setup.sh` (una volta, con rete) e Docker. Non sceglie un runtime: vedi VOX-01.
voice wav lang runtime="whisper:base":
    cargo run -p regia-spike-vox01 --release --example run -- --runtime {{runtime}} --wav {{wav}} --lang {{lang}} --transcripts-dir target/voice
    cargo run -p regia-domain --features synthetic --example capture -- --transcript target/voice/$(basename {{wav}} .wav).json --store target/demo-store.jsonl --circle {{DEMO_CIRCLE}}
