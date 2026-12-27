# HT-09 — Trascrizione di una nota vocale

| Campo | Valore |
|---|---|
| ID | HT-09 |
| Area | evidenza per VOX-01 |
| Tempo massimo | 2 h |
| Stato | pronta |
| Issue | da aprire con template `Human task` |

## Perché serve una persona

Il benchmark VOX-01 usa audio sintetico (TTS). Serve una persona a leggere ad alta voce, con il proprio microfono, e a
giudicare se la trascrizione è abbastanza fedele da poterci agire sopra. La lettura umana è una metrica, mai un gate.

## Obiettivo

Registrare alcune note sintetiche, trascriverle in locale e senza rete e contare gli errori. Non è un prodotto, non sceglie un runtime (ADR-009 resta aperto).

## Input e prerequisiti

- Docker avviato, una shell `sh` (su Windows: Git Bash), `ffmpeg`
- Setup una tantum, **con rete**, circa 1 GB: `sh spikes/vox01/scripts/setup.sh`
- Un registratore qualsiasi (anche il telefono)
- Le frasi di [`scripts-v1.jsonl`](../../experiments/vox-01/golden/scripts-v1.jsonl). **Leggi solo quelle**: niente
  nomi, numeri o fatti veri. L'audio resta sul tuo computer e non va nel repo.

Non serve `cargo` installato: tutto gira in container. La prima esecuzione compila e richiede alcuni minuti.

## Procedura

1. Registra 5 frasi (per esempio `it-001`, `it-005`, `it-007`, `it-010`, e una in inglese `en-001`): sono note con una
   data o un'ora, dove un errore pesa di più.
2. Converti ogni file nel formato richiesto, chiamandolo come l'id della frase:
   `ffmpeg -i registrazione.m4a -ar 16000 -ac 1 -c:a pcm_s16le target/it-001.wav`
3. Trascrivi: `sh spikes/vox01/scripts/in-docker.sh note target/it-001.wav it` (runtime di default
   `vosk:small`). Ripeti la stessa nota con `whisper:base` come terzo argomento e annota quale testo è più fedele.
4. Confronta il campo `text` stampato con la frase letta e conta le parole sbagliate, mancanti o aggiunte.
5. Prova un WAV nel formato sbagliato (`ffmpeg -i registrazione.m4a -ar 44100 -c:a pcm_s16le target/prova.wav`, poi
   `note`): deve essere rifiutato con il comando `ffmpeg` suggerito. Prova anche un nome
   con uno spazio (`target/prova 2.wav`): deve essere rifiutato prima di trascrivere.

## Comandi

```sh
sh spikes/vox01/scripts/in-docker.sh note target/it-001.wav it
sh spikes/vox01/scripts/in-docker.sh note target/it-001.wav it whisper:base
```

## Limite noto: il canary pronunciato

Il marcatore `CANARY-` scritto viene rifiutato. **Pronunciato, può essere trascritto con un'altra parola e passare**
(osservato in VOX-01). Non considerare la cattura vocale un filtro per contenuti sensibili: non dettare mai dati veri.

## Risultato da registrare

| Frase | Runtime | Parole nella frase | Errori | Data e ora trascritte giuste? (sì/no) | Note |
|---|---|---|---|---|---|
| it-001 | vosk:small | | | | |

Va in `docs/experiments/vox-01/results-human-<data>.md`, con OS, dispositivo di registrazione e rumore ambientale.
Nessun audio in PR o issue.

## Criteri di accettazione

- [ ] Almeno 5 note, ognuna con entrambi i runtime
- [ ] WAV nel formato sbagliato provato
- [ ] Risultato scritto e commento di stato sull'issue
