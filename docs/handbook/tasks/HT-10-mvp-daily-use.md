# HT-10 — Regìa sul telefono per 14 giorni

| Campo | Valore |
|---|---|
| ID | HT-10 |
| Area | uso quotidiano di MVP-1, evidenza per il trial di ADR-012 (run ridotto di CL-01) |
| Tempo massimo | 15 min il primo giorno, poi 2 min al giorno per 14 giorni |
| Stato | pronta (Android); iPhone dopo la prima build provata su Mac |
| Issue | da aprire con template `Human task` |

## Perché serve una persona

Un test automatico non sa se un promemoria arriva davvero ad app chiusa, dopo un riavvio o col telefono in tasca, né
se la data proposta da una frase detta di fretta è quella giusta. Serve l'owner, con le sue note vere, sul suo telefono.

## Obiettivo

Usare l'app come unico posto per appunti e promemoria per 14 giorni e contare quello che va storto. Il risultato, con
le metriche di [CL-01 run ridotto](../../experiments/CL-01-client-comparison.md#reduced-run-mvp-1-owner-decision-2026-12-10),
decide se ADR-012 passa a `accepted (trial)` o si riapre.

## Input e prerequisiti

- Un telefono Android 8 (API 26) o più recente, a 64 bit
- L'APK: `sh apps/mobile/scripts/build-apk.sh` dalla radice del repo (Docker avviato, la prima volta circa 20 minuti)
- Dati: solo i tuoi, solo sul telefono (decisione del 2026-12-10). Impegni di casa ammessi, anche visite, scuola
  e bollette (decisione del 2026-12-24); niente referti o diagnosi, password, numeri di conto o di carta, documenti
  d'identità. Non copiare note vere nel repo, nelle issue o nei log.

## Procedura

1. Installa l'APK (`adb install -r app-release.apk`, oppure copialo sul telefono e aprilo). Accetta le notifiche e,
   se Android lo chiede, gli "allarmi e promemoria".
2. Ogni giorno scrivi o detta (microfono della tastiera) quello che ti viene in mente: appuntamenti, cose da fare,
   spesa. Conferma, cambia o scarta la data proposta.
3. Prova una volta ciascuno: riavvio del telefono con un promemoria in attesa; app chiusa dal multitasking; modalità
   aereo; una nota senza data; una nota con solo il giorno ("domani").
4. Per MVP-11, una volta ciascuno: un impegno «solo per me» con l'avviso un'ora prima; un avviso cambiato; dieci domande
   alla lente, contando le risposte giuste; cinque fogli veri fotografati (dritto, storto, con poca luce), contando
   quante volte titolo, data e ora sono giusti; una nota eliminata e ripristinata.
5. L'aggiornamento: se avevi la 0.10, dopo l'installazione controlla che note, spesa e promemoria ci siano tutti.
6. Velocità dell'archivio: `sh apps/mobile/scripts/bench-phone.sh` col telefono collegato (nessuna nota tua è letta).
   Una modifica con 5000 note deve stare sotto 50 ms al p95 (ADR-002).
7. Ogni sera segna nella tabella qui sotto solo i numeri, mai il testo delle note.

## Risultato da registrare

| Giorno | Note | Date proposte giuste | Sbagliate | Mancate | Promemoria arrivati | In ritardo (> 1 min) | Non arrivati | Crash |
|---|---|---|---|---|---|---|---|---|

In fondo: modello del telefono, versione di Android, dimensione dell'APK, tempo percepito tra invio e proposta,
problemi di accessibilità (testo grande, TalkBack). Una frase che ha dato una data sbagliata si descrive con parole
diverse (per esempio "giorno della settimana senza ora"), non si copia.

## Limiti noti

- Il fuso è quello del telefono: un promemoria confermato è un istante preciso, quindi dopo un viaggio in un altro
  fuso scatta all'ora del fuso di partenza (WF-05).
- `allowBackup` è spento di proposito: il backup è quello cifrato che salvi tu dal pulsante in alto (MVP-5b). Prova una volta il ripristino su un'installazione nuova prima di fidarti.
- Se compare "Archivio danneggiato", segnala e non cancellare l'app.

## Criteri di accettazione

- [ ] 14 giorni compilati, anche con zero note
- [ ] Le prove del punto 3 fatte e riportate
- [ ] Ogni promemoria non arrivato o crash descritto (quando, cosa stavi facendo)
- [ ] Risultato in `docs/experiments/cl-01/` e commento di stato sull'issue
