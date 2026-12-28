# HT-11 — Regìa in prova da altre persone per 14 giorni

| Campo | Valore |
|---|---|
| ID | HT-11 |
| Area | MVP-9: prima prova con una persona diversa dall'owner |
| Tempo massimo | owner: 30 min per tester (installazione e spiegazione); tester: 2 min al giorno per 14 giorni, 10 min di questionario |
| Stato | pronta (Android) dopo HT-10, con l'APK firmato di MVP-11 |
| Issue | da aprire con template `Human task` |

## Perché serve una persona

L'owner sa già come funziona Regìa. Serve qualcuno che non lo sa, per scoprire se onboarding, liste e proposte si
capiscono da sole e se una proposta ("di solito compri il latte ogni 5 giorni") aiuta o disturba.

## Obiettivo

Un familiare o un amico usa l'app per 14 giorni per note, promemoria e spesa. Si misura quanto funziona, mai cosa scrive.
Durante la prova l'app riceve solo correzioni, nessuna funzione nuova. Una persona non dimostra che esiste un mercato:
serve a decidere se allargare a 3-5 famiglie.

| Misura | Avanti | Fermarsi e ripensare |
|---|---|---|
| Giorni d'uso | almeno 10 su 14 | meno di 5 |
| Promemoria persi | 0 | qualsiasi perdita non spiegata |
| Proposte giuste senza correzioni | almeno 8 su 10 | meno di 6 su 10 |
| Ti dispiacerebbe perderla? | sì | no |

Un risultato in mezzo: si corregge ciò che ha disturbato di più e si ripete la prova.

## Input e prerequisiti

- Telefoni Android 8 (API 26) o più recenti, a 64 bit
- L'APK di release firmato con la chiave dell'owner (senza la stessa chiave gli aggiornamenti non si installano sopra)
- [Guida di installazione](../install-android.md) da dare a ogni tester
- Dati: solo quelli del tester, solo sul suo telefono (decisione del 2026-12-11). Impegni di casa ammessi, anche
  visite, scuola e bollette (decisione del 2026-12-24); niente referti o diagnosi, password, numeri di conto o di
  carta, documenti d'identità. Nessun dato esce dal telefono: non chiedere screenshot di note o liste.

## Procedura

1. L'owner installa l'app con il tester e gli fa leggere la pagina iniziale (cosa fa, dove restano i dati, cosa non
   scrivere, il backup cifrato e il codice di recupero).
2. Insieme, sul telefono del tester: copiare un messaggio di WhatsApp e portarlo in Regìa con **Incolla**; guardare se
   WhatsApp offre anche "Condividi" per un messaggio di testo, e annotarlo; impostare un promemoria a 5 minuti, chiudere
   l'app e controllare che arrivi.
3. Il tester la usa come vuole: note, promemoria, lista della spesa, spuntando quello che compra.
4. Dopo 14 giorni il tester compila il questionario (sotto). Le risposte sono numeri e scelte, mai il testo delle note.
5. L'owner riporta le risposte, senza nomi, in `docs/experiments/cl-01/` e chiude l'issue.

## Questionario (anonimo)

| Domanda | Risposta |
|---|---|
| Giorni in cui hai usato l'app | 0-14 |
| Note scritte (circa) | numero |
| Su 10 date o persone proposte, quante erano giuste senza correggerle? | 0-10 |
| Liste della spesa riconosciute bene / da correggere / non riconosciute | tre numeri |
| Proposte "Potrebbe servirti" ricevute / accettate / scartate | tre numeri |
| Le proposte erano utili? | 1-5 |
| Hai mai pensato che una proposta fosse un promemoria già confermato? | sì / no |
| Promemoria non arrivati o in ritardo | numero |
| Messaggi portati da un'altra app con Incolla o Condividi / note inviate a qualcuno | due numeri |
| Sapevi che una nota inviata esce dalla cifratura di Regìa? | sì / no |
| Crash o messaggi d'errore (descritti senza contenuto) | testo breve |
| La pagina iniziale era chiara su dati e limiti? | 1-5 |
| Ti dispiacerebbe se da domani non potessi più usarla? | sì / no |
| Cosa ti è mancato di più? | testo breve, senza dati personali |

## Limiti noti

- Il backup è cifrato e lo salva il tester: senza il suo codice di recupero nessuno può aprirlo (R-20, R-29).
- Le proposte servono almeno tre acquisti dello stesso articolo: nei primi giorni non ne arrivano.
- Nessuna condivisione tra persone: la lista è solo di chi la scrive.

## Criteri di accettazione

- [ ] Il tester ha compilato il questionario e il risultato è confrontato con la tabella delle soglie
- [ ] Nessun dato personale nel repo, nelle issue o nei messaggi di feedback
- [ ] Ogni crash, promemoria perso o proposta confusa è un'issue, descritta senza contenuto
- [ ] Il risultato aggiorna R-20, R-21 e R-22 nel [registro dei rischi](../../risk-register.md)
