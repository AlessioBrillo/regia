# HT-08 — Audit e reminder leggibili

| Campo | Valore |
|---|---|
| ID | HT-08 |
| Area | verifica della slice |
| Tempo massimo | 1,5 h |
| Stato | pronta |
| Issue | da aprire con template `Human task` |

## Perché serve una persona

Un agente può eseguire le viste e produrre i conteggi, ma serve una persona a giudicare se una riga di
audit spiega davvero *cosa è stato autorizzato, da chi e in quale cerchia*, e se un reminder dice
*chi deve fare cosa e quando* senza rivelare il testo catturato. Sono giudizi di chiarezza, non
decisioni architetturali.

## Obiettivo

Leggere audit e reminder della slice con due comandi read-only, verificando che siano comprensibili,
che la cerchia e l'owner filtrino davvero, che il confine `due` sia corretto e che nessun contenuto
esca dagli store. La vista **non è access control**: non autentica nessuno e non ratifica ADR-010
(storage, retention e controllo degli accessi restano aperti). Non è uno scheduler (ADR-007 resta
aperto) e non introduce zone IANA (WF-05 resta aperto).

## Input e prerequisiti

- HT-06 e HT-07 completate; una corsa pulita con un tag nuovo, per esempio `just slice 2`, con i passi
  interattivi (`just review` e `act` con risposta `y`) completati
- `target/slice-2-audit.jsonl` e `target/slice-2-reminders.jsonl` presenti
- `regia-domain` con feature `synthetic`; solo dati sintetici, nessun dato personale

## Procedura

1. Esegui `just audit target/slice-2-audit.jsonl`. Deve esserci una riga per ogni evento visibile,
   con tempi RFC 3339, `id` (proprio di ogni record), `action` (l'azione a cui si riferisce), `circle`, `actor`, `decision`, `result`,
   `policy`, `approver` e `sources` con i relativi ID. Un `deny` deve riportare `approver=none`; un
   `allow` deve riportare un ID.
2. Controlla la riga dei conteggi: `visible`, `withheld circle` e `refused`. Su una corsa pulita
   `refused` è 0. Se esegui la vista con una cerchia diversa da quella della slice, tutte le righe
   devono finire in `withheld circle` ed exit 0: la vista non mostra nulla di altrui.
3. Esegui `just reminders target/slice-2-reminders.jsonl`. Deve esserci una riga per il reminder
   dell'azione completata, con `due_at`, `id`, `circle`, `owner`, `created_at` e `status`. Con il
   `--now` predefinito (ora reale UTC) il reminder del 2027 risulta `upcoming`.
4. Riesegui il comando diretto con `--now 2027-01-02T00:00:00Z`: lo stesso reminder deve passare a
   `status=due`. Il confine è `due_at <= now`; se imposti `--now` esattamente a `due_at` il reminder
   è ancora `due`. Non usare fuse orarie: `--now` accetta solo RFC 3339.
5. Verifica che le viste siano read-only: annota data/ora di modifica o hash dei due file JSONL prima
   e dopo i comandi. Non devono cambiare. Le viste non hanno `--raw`: scrivono solo stdout.
6. Verifica l'assenza di contenuto: nessun testo catturato, nessun `payload`, `prompt`, `CANARY-`,
   nessun locator delle sorgenti. Le fonti sono mostrate solo come ID e conteggio.
7. Esegui `just verify target/slice-2-store.jsonl target/slice-2-audit.jsonl target/slice-2-reminders.jsonl`:
   deve riportare `result: PASS`, con audit e reminder in pari numero di righe valide e conteggi di
   cerchia coerenti con le viste.
8. Esegui `just slice-check`: il test end-to-end copre anche un audit e un reminder di un'altra
   cerchia, contati come `withheld` senza falsare il `PASS`. Non serve ricostruirli a mano.
9. Caso negativo: copia `target/slice-2-audit.jsonl` in `target/ht08-bad.jsonl`, aggiungi una riga
   contenente `"payload"` o `CANARY-`, poi esegui la vista su questa copia. Il comando deve uscire
   con codice 1, segnalare il numero di riga e **non** stampare il token vietato. Elimina la copia.

## Comandi

```sh
# Viste leggibili, senza scrittura:
just audit target/slice-2-audit.jsonl
just reminders target/slice-2-reminders.jsonl

# Confine due/esattamente alla scadenza:
cargo run -p regia-domain --features synthetic --example reminders -- \
  --reminder-store target/slice-2-reminders.jsonl \
  --circle 01a21ee0-d408-7000-8000-000000000001 \
  --owner 01a21ee0-d408-7000-8000-000000000002 \
  --now 2027-01-01T09:00:00Z

# Verifica delle viste e della slice:
just verify target/slice-2-store.jsonl target/slice-2-audit.jsonl target/slice-2-reminders.jsonl
just slice-check
```

Il `--circle` e il `--owner` sopra sono i valori predefiniti della demo (`just slice` usa lo stesso
cerchio). Se la slice è stata eseguita con valori diversi, usa quelli. `--owner` è obbligatorio: i
reminder di altri proprietari sono contati come `withheld owner`, non stampati.

## Evidenze da conservare

- Output grezzo di `just audit` e `just reminders`, con data, OS e versione di `rustc`
- Conteggi di `visible`, `withheld circle`, `withheld owner` e `refused` delle due viste
- Output con `--now` prima e dopo il confine, con il cambio di `status`
- Conferma che gli hash/mtime degli store non sono cambiati
- Output del caso negativo con token vietato, con codice di uscita e senza il token stampato
- RAW di `just verify` (`result: PASS`) e di `just slice-check`

## Criteri di accettazione

- [ ] Ogni riga di audit mostra cerchia, actor, decisione, risultato, policy, approvatore e fonti
- [ ] Un `deny` ha `approver=none`; un `allow` ha un ID di approvatore
- [ ] Ogni riga di reminder mostra `due_at`, `owner`, `created_at` e `status`
- [ ] `due_at == now` è classificato `due`; un istante dopo è `upcoming`
- [ ] Record di altre cerchie e di altri owner sono contati, non stampati
- [ ] Nessun contenuto, nessun `CANARY-`, nessun locator nelle viste
- [ ] Gli store JSONL non sono modificati dalle viste
- [ ] Token vietato o riga malformata danno exit 1 senza eco del token
- [ ] `just verify` e `just slice-check` verdi
- [ ] Nessun dato personale; nessun ADR accettato; AR solo `partial`

## Dove finisce il risultato

Commento sull'issue con esito e blocchi; RAW in locale, non versionato. Se trovi un'ambiguità nel
testo di questa card, apri una PR con la correzione oppure commenta con `needs-owner`.

## Se ti blocchi

Commenta con `needs-owner` allegando il comando e l'errore. Non usare dati reali per aggirare il
blocco e non modificare una soglia per far passare la verifica.
