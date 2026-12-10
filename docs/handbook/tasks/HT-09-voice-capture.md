# HT-09 — Nota vocale fino all'audit

| Campo | Valore |
|---|---|
| ID | HT-09 |
| Area | verifica della slice con la voce, evidenza per VOX-01 |
| Tempo massimo | 2 h |
| Stato | pronta |
| Issue | da aprire con template `Human task` |

## Perché serve una persona

Il benchmark VOX-01 usa audio sintetico (TTS). Serve una persona a leggere ad alta voce, con il proprio microfono, e a
giudicare se la trascrizione è abbastanza fedele da poterci agire sopra e se la citazione `voice mm:ss` basta per
ritrovare il punto nell'audio. La lettura umana è una metrica, mai un gate.

## Obiettivo

Registrare alcune note sintetiche, trascriverle in locale e senza rete, confermare la scadenza proposta e farle passare
per cattura, review, query citata, azione approvata con promemoria e verifica. Non è un prodotto, non sceglie un runtime (ADR-009 resta aperto).

## Input e prerequisiti

- Docker avviato, una shell `sh` (su Windows: Git Bash), `ffmpeg`
- Setup una tantum, **con rete**, circa 1 GB: `sh spikes/vox01/scripts/setup.sh`
- Un registratore qualsiasi (anche il telefono)
- Le frasi di [`scripts-v1.jsonl`](../../experiments/vox-01/golden/scripts-v1.jsonl). **Leggi solo quelle**: niente
  nomi, numeri o fatti veri. L'audio resta sul tuo computer e non va nel repo.

Non serve `cargo` installato: tutto gira in container. La prima esecuzione compila e richiede alcuni minuti.

## Procedura

1. Registra 5 frasi (per esempio `it-001`, `it-005`, `it-007`, `it-010`, e una in inglese `en-001`): sono note con una
   data o un'ora, così il passo `extract` ha qualcosa da proporre.
2. Converti ogni file nel formato richiesto, chiamandolo come l'id della frase:
   `ffmpeg -i registrazione.m4a -ar 16000 -ac 1 -c:a pcm_s16le target/it-001.wav`
3. Trascrivi e cattura: `sh spikes/vox01/scripts/in-docker.sh note target/it-001.wav it` (runtime di default
   `vosk:small`). Ripeti la stessa nota con `whisper:base` come terzo argomento e annota quale testo è più fedele.
4. Confronta la riga `transcript:` con la frase letta e conta le parole sbagliate, mancanti o aggiunte.
5. Esegui `extract`: per ogni nota propone una scadenza con l'evidenza (`norm-1 + r0-rules-1`). Rispondi `y` solo se
   data e ora sono quelle che hai detto; se la nota ha il giorno ma non l'ora, scrivi l'ora (invio = 09:00). Lo script
   passa l'offset orario del tuo computer: controlla che l'ora proposta sia quella locale.
6. Esegui review, query, azione e verifica (comandi sotto). Controlla che:
   - la query mostri `locator: voice mm:ss.mmm-mm:ss.mmm`;
   - la review proponga un'area con la sua evidenza (rispondi `n` se è sbagliata);
   - l'azione chieda la tua approvazione, crei il reminder alla scadenza confermata e l'audit non contenga il testo;
   - `act` su una nota senza scadenza confermata si fermi senza scrivere nulla;
   - `verify` termini con `result: PASS`.
7. Prova un WAV nel formato sbagliato (`ffmpeg -i registrazione.m4a -ar 44100 -c:a pcm_s16le target/prova.wav`, poi
   `note`): deve essere rifiutato con il comando `ffmpeg` suggerito, senza scrivere nulla nello store. Prova anche un nome
   con uno spazio (`target/prova 2.wav`): deve essere rifiutato prima di trascrivere.

## Comandi

```sh
R=spikes/vox01/scripts/in-docker.sh
D="run -q --locked -p regia-domain --features synthetic --example"
C=01a21ee0-d408-7000-8000-000000000001

sh $R note target/it-001.wav it
sh $R extract
sh $R cargo $D review -- --store target/demo-store.jsonl --circle $C --areas core/domain/examples/demo-areas.json
sh $R cargo $D query -- --store target/demo-store.jsonl --circle $C --areas core/domain/examples/demo-areas.json --q dentista
sh $R cargo $D act -- --store target/demo-store.jsonl --circle $C --audit-store target/demo-audit.jsonl \
  --reminder-store target/demo-reminders.jsonl --q dentista --policy allow
sh $R cargo $D verify -- --store target/demo-store.jsonl --circle $C --audit-store target/demo-audit.jsonl \
  --reminder-store target/demo-reminders.jsonl --raw target/verify-raw.txt
```

Se la shell risponde `the input device is not a TTY`, anteponi `winpty` o usa Windows Terminal.

## Limite noto: il canary pronunciato

Il marcatore `CANARY-` scritto viene rifiutato. **Pronunciato, può essere trascritto con un'altra parola e passare**
(osservato in VOX-01). Non considerare la cattura vocale un filtro per contenuti sensibili: non dettare mai dati veri.

## Risultato da registrare

| Frase | Runtime | Parole nella frase | Errori | Scadenza proposta giusta? (sì/no/nessuna) | La citazione basta? (sì/no) | Note |
|---|---|---|---|---|---|---|
| it-001 | vosk:small | | | | | |

Va in `docs/experiments/vox-01/results-human-<data>.md`, con OS, dispositivo di registrazione e rumore ambientale.
Nessun audio in PR o issue.

## Criteri di accettazione

- [ ] Almeno 5 note, ognuna con entrambi i runtime
- [ ] Per ogni nota: scadenza proposta da `extract` giudicata (giusta, sbagliata o nessuna)
- [ ] `verify` con `result: PASS`, oppure la `failure` riportata com'è
- [ ] WAV nel formato sbagliato provato
- [ ] Risultato scritto e commento di stato sull'issue
