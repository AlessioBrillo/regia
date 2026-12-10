# HT-07 — Demo end-to-end: azione governata e audit

| Campo | Valore |
|---|---|
| ID | HT-07 |
| Area | development e verifica della slice |
| Tempo massimo | 2 h |
| Stato | pronta |
| Issue | da aprire con template `Human task` |

## Perché serve una persona

Un agente può eseguire i comandi e produrre il RAW, ma serve una persona a decidere se la proposta d'azione,
l'approvazione richiesta e il record di audit sono comprensibili: si capisce cosa è stato autorizzato e da dove viene,
senza che il record contenga il testo? Sono giudizi di chiarezza, non decisioni architetturali.

## Obiettivo

Eseguire una cattura sintetica, trasformarla in una proposta d'azione, negarla o approvarla esplicitamente e ritrovare
il corrispondente record di audit, verificando che la catena sia comprensibile e che nessun contenuto entri nell'audit.

Questa demo **non è un prodotto**: è un eseguibile del dominio con dati sintetici. Non accetta alcun ADR, non decide
storage, sync, policy engine, chiavi o runtime di workflow. La decisione di policy è fornita da chi esegue il comando;
il modello non autorizza nulla. Il *reminder* della catena G2 è un record di dominio content-free, emesso solo
quando l'azione autorizzata raggiunge `completed` e solo se chi esegue passa `--reminder-store`; la scadenza è
quella del task confermata da una persona (passo `extract`), oppure `--due-at` se indicato:
non è uno scheduler e non introduce zone IANA (WF-05 resta aperto). Gli ADR restano invariati; gli stati AR
passano solo a `partial` con i limiti dichiarati nei requisiti. Una demo non è una verifica completa.

Dopo l'aggiunta di `target_circle` e `approver` lo schema dell'audit è incompatibile con i file generati in
precedenza: per una corsa pulita usa un tag nuovo (`just slice 2`). Le righe vecchie vengono contate come
`refused`, non migrate né riscritte.

## Input e prerequisiti

- Card e issue collegate
- HT-01 completata (ambiente verificato) e HT-06 completata (store `target/demo-store.jsonl` già presente)
- `regia-domain` con feature `synthetic`; solo il testo sintetico della card, nessun dato personale

## Procedura

1. Se lo store non esiste, esegui `just demo` e conserva l'id stampato da `capture`.
2. Esegui `act` senza `--policy`: la decisione deve essere `deny`, lo stato `denied` e il risultato dell'audit
   `not_attempted`. Nessuna esecuzione deve comparire nell'output.
3. Esegui `act` con `--policy allow` e rispondi `n`: nessuna esecuzione, audit con decisione negata.
4. Esegui `act` con `--policy allow` e rispondi `y`: la catena deve arrivare a `completed` e l'audit deve riportare
   `allow` / `succeeded`.
5. Esegui `just act-remind "2027-01-01T09:00:00Z"` (oppure `act` con `--due-at` e `--reminder-store`) e rispondi
   `y`: la catena arriva a `completed`, l'output riporta `reminder: <id> due <...>` e
   `target/demo-reminders.jsonl` riceve una sola riga con identificatori, tempi e cerchio, senza testo.
   Se rispondi `n`, o se la policy nega, nessuna riga viene scritta: verifica che il file non cresca.
6. Apri `target/demo-audit.jsonl`: verifica che contenga solo identificatori, tempi, cerchio (`target_circle`),
   decisione, approvatore (`approver`), versione di policy, risultato e riferimenti a sorgenti. Il campo `actor` è il
   principal sintetico dichiarato, stampato anche nell'output come `principal:`. Con `allow` l'approvatore è presente;
   con `deny` è `null` e l'output riporta `approver: none`. Non deve contenere il testo catturato, né `CANARY-`. Lo
   stesso vale per il reminder store, che riporta `circle` e `owner`.
7. Con `--policy allow` gli hash sono derivati dal contesto di policy e dal proposal reali: non compare alcun
   `warning` e i controlli di binding sono significativi. Il `warning` compare solo se passi esplicitamente i vecchi
   valori demo `--policy-hash demo-policy-v1` o `--proposal-hash demo-proposal-v1`. Un override da CLI non può
   produrre un rifiuto stale, perché approvazione e contesto usano lo stesso valore: i casi negativi sono nei test
   automatici (passo 9).
8. Verifica che l'output riporti `sources`, `refused lines` e `withheld` separati per etichetta e cerchio.
9. I casi negativi (approvazione stale, scaduta, cerchio diverso, contesto di policy cambiato) sono coperti dai test
   automatici `cargo test -p regia-domain --test slice`, `--test workflow`, `--test fingerprint` e `--test reminder`
   (emissione solo a `completed`); l'idempotenza W-03/W-04 è coperta da `--test idempotency`: non serve ripeterli a
   mano.
10. Esegui `just verify`: il report deve riportare `result: PASS`, con una riga di reminder per
    l'azione autorizzata e nessun contenuto negli store content-free. Se compare una `failure`, va
    spiegata con comando ed errore, non aggirata cambiando una soglia.
11. Esegui `just audit` e `just reminders`: le viste devono mostrare una riga per record visibile, con
    tempi RFC 3339, cerchio, actor/owner, decisione/risultato, approvatore e i conteggi finali. I record di
    altre cerchie devono comparire solo nei conteggi (`withheld circle`), non nelle righe. Le viste non scrivono
    sugli store.
12. Conserva il RAW in locale, fuori dal repo. Non copiare input reali.

## Comandi

```sh
# Reproduce lo store sintetico, se necessario:
just demo

# Trace del flusso con default deny (fail closed):
cargo run -p regia-domain --features synthetic --example act -- \
  --store target/demo-store.jsonl \
  --circle 01a21ee0-d408-7000-8000-000000000001 \
  --audit-store target/demo-audit.jsonl --q "anna"

# Catena completa, con approvazione umana (rispondi y o n):
cargo run -p regia-domain --features synthetic --example act -- \
  --store target/demo-store.jsonl \
  --circle 01a21ee0-d408-7000-8000-000000000001 \
  --audit-store target/demo-audit.jsonl --q "anna" --policy allow

# Catena completa con promemoria (rispondi y): due-at è esplicito, il reminder è content-free:
just act-remind "2027-01-01T09:00:00Z"
cargo run -p regia-domain --features synthetic --example act -- \
  --store target/demo-store.jsonl \
  --circle 01a21ee0-d408-7000-8000-000000000001 \
  --audit-store target/demo-audit.jsonl \
  --reminder-store target/demo-reminders.jsonl \
  --q "anna" --policy allow --due-at "2027-01-01T09:00:00Z"

# In alternativa a --q, punta a un id preciso stampato da capture:
cargo run -p regia-domain --features synthetic --example act -- \
  --store target/demo-store.jsonl \
  --circle 01a21ee0-d408-7000-8000-000000000001 \
  --audit-store target/demo-audit.jsonl --object <id-stampato-da-capture> --policy allow

# Test dei casi negativi e del binding degli hash derivati:
cargo test -p regia-domain --features synthetic --test slice --test fingerprint --test reminder
cargo test -p regia-domain --test workflow --test idempotency

# Report automatico sui tre store (cattura, audit, reminder):
just verify

# Viste read-only di audit e reminder: leggono, non scrivono, e non mostrano contenuto:
just audit
just reminders

# Con i file di un tag nuovo, passa il percorso:
just audit target/slice-2-audit.jsonl
just reminders target/slice-2-reminders.jsonl
```

`--audit-store` è un file JSONL in append, come lo store della demo: eseguire più volte aggiunge righe. Entrambi i file
stanno sotto `target/`, che è gitignored, e devono essere percorsi diversi. `--q` deve corrispondere a **una sola**
attività visibile: se ne trova diverse, il comando rifiuta e bisogna usare `--object` con l'id stampato da `capture`.
`--principal` (richiedente, default sintetico `01a21ee0-d408-7000-8000-000000000002`) e `--approver` (approvatore,
default `01a21ee0-d408-7000-8000-000000000003`) sono identità distinte; l'audit riporta il richiedente come `actor`,
mentre l'approvatore compare nella traccia dell'evento. `--risk-class` e `--reversibility` sono dichiarazioni del
chiamante, non decisioni di policy. `--policy-hash` e `--proposal-hash` **non** hanno più valori demo di default:
sono derivati dal contesto di policy (decisione dichiarata, versione, cerchio, richiedente) e dal proposal completo
tramite `regia_domain::fingerprint` (SHA-256 con domain separation, solo sotto la feature `synthetic`). Gli override
espliciti restano disponibili per riprodurre casi negativi; se passi i vecchi valori demo compare il `warning`.
`--idempotency-key`, `--policy-version` e `--action-type` hanno valori demo dichiarati e possono essere sostituiti;
non sono fingerprint reali. `--due-at` accetta solo RFC 3339, deve essere nel futuro e richiede `--reminder-store`; senza `--due-at` serve
una scadenza confermata sul task, altrimenti `act` si ferma prima di scrivere qualsiasi cosa. Il reminder
nasce solo se la catena raggiunge `completed` con `allow`, contiene solo identificatori e tempi, e non è uno scheduler.
L'ora resta a offset fisso: zone IANA e DST appartengono a WF-05, non a questo incremento.

## Evidenze da conservare

- Output grezzo dei tre comandi, con data, OS e versione di `rustc`
- Conferma che il default è `deny` e che `n` non produce esecuzione
- Conferma che con hash derivati non compare il `warning`, e che compare con i vecchi valori demo espliciti
- RAW della risposta `y`, con gli stati attraversati fino a `completed`
- Contenuto di `target/demo-audit.jsonl`: campi presenti (cerchia e approvatore compresi), assenza di testo catturato e di `CANARY-`
- Contenuto di `target/demo-reminders.jsonl`: una riga per azione completata, solo identificatori e tempi, nessun `CANARY-`
- RAW del report `just verify`, con `result: PASS` e i conteggi dei tre store
- Output di `just audit` e `just reminders`, con le righe visibili e i conteggi di visibili/esteri/rifiutati
- Conteggio `sources`/`withheld`/`refused lines`, i campi `principal`/`approver` e risultati dei due comandi di test

## Criteri di accettazione

- [ ] Default `deny`: stato `denied`, audit `not_attempted`, nessuna esecuzione
- [ ] `--policy allow` + `y`: stato `completed`, audit `allow` / `succeeded`, sorgente citata
- [ ] `--policy allow` + `n`: nessuna esecuzione, audit negato
- [ ] L'audit non contiene payload, prompt, testo catturato o `CANARY-`
- [ ] L'audit riporta `target_circle` e, per un `allow`, un approvatore; il `deny` ha `approver: none`
- [ ] `just audit` e `just reminders` mostrano le righe visibili, i conteggi e nessun contenuto
- [ ] Reminder emesso solo con `allow` + `y` + `completed`; nessuna riga con `deny` o `n`
- [ ] Il reminder store contiene solo identificatori, tempi e cerchio; nessun testo catturato o `CANARY-`
- [ ] Nessun `warning` con hash derivati; `warning` presente solo con i vecchi valori demo espliciti
- [ ] Righe malformate e oggetti trattenuti contati, non silenziati; selezione ambigua rifiutata
- [ ] Test dei casi negativi eseguiti e verdi
- [ ] Report automatico `PASS` (`just verify`); eventuali failure spiegate, non modulate
- [ ] Nessun dato personale nei file prodotti
- [ ] Nessun ADR accettato, nessuna decisione aperta ratificata, AR aggiornati solo a `partial`

## Dove finisce il risultato

Commento sull'issue con esito e blocchi; RAW in locale, non versionato. Se trovi un'ambiguità nel testo di questa card,
apri una PR con la correzione oppure commenta con `needs-owner`.

## Se ti blocchi

Commenta con `needs-owner` allegando il comando e l'errore. Non usare dati reali per aggirare il blocco e non
modificare una soglia per far passare la verifica.
