# HT-11 — Regìa in prova da altre persone per 14 giorni

| Campo | Valore |
|---|---|
| ID | HT-11 |
| Area | MVP-2 ("La spesa che si ricorda"): prima prova con persone diverse dall'owner |
| Tempo massimo | owner: 30 min per tester (installazione e spiegazione); tester: 2 min al giorno per 14 giorni, 10 min di questionario |
| Stato | pronta (Android) quando l'APK firmato di MVP-2 è disponibile |
| Issue | da aprire con template `Human task` |

## Perché serve una persona

L'owner sa già come funziona Regìa. Serve qualcuno che non lo sa, per scoprire se onboarding, liste e proposte si
capiscono da sole e se una proposta ("di solito compri il latte ogni 5 giorni") aiuta o disturba.

## Obiettivo

Da 3 a 5 persone invitate usano l'app per 14 giorni per note, promemoria e spesa. Si misura quanto funziona, mai cosa
scrivono.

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
2. Il tester la usa come vuole: note, promemoria, lista della spesa, spuntando quello che compra.
3. Dopo 14 giorni il tester compila il questionario (sotto). Le risposte sono numeri e scelte, mai il testo delle note.
4. L'owner riporta le risposte, senza nomi, in `docs/experiments/cl-01/` e chiude l'issue.

## Questionario (anonimo)

| Domanda | Risposta |
|---|---|
| Giorni in cui hai usato l'app | 0-14 |
| Note scritte (circa) | numero |
| Liste della spesa riconosciute bene / da correggere / non riconosciute | tre numeri |
| Proposte "Potrebbe servirti" ricevute / accettate / scartate | tre numeri |
| Le proposte erano utili? | 1-5 |
| Hai mai pensato che una proposta fosse un promemoria già confermato? | sì / no |
| Promemoria non arrivati o in ritardo | numero |
| Messaggi portati da un'altra app con Incolla o Condividi / note inviate a qualcuno | due numeri |
| Sapevi che una nota inviata esce dalla cifratura di Regìa? | sì / no |
| Crash o messaggi d'errore (descritti senza contenuto) | testo breve |
| La pagina iniziale era chiara su dati e limiti? | 1-5 |
| Cosa ti è mancato di più? | testo breve, senza dati personali |

## Limiti noti

- Il backup è cifrato e lo salva il tester: senza il suo codice di recupero nessuno può aprirlo (R-20, R-29).
- Le proposte servono almeno tre acquisti dello stesso articolo: nei primi giorni non ne arrivano.
- Nessuna condivisione tra persone: la lista è solo di chi la scrive.

## Criteri di accettazione

- [ ] Almeno 3 tester hanno compilato il questionario
- [ ] Nessun dato personale nel repo, nelle issue o nei messaggi di feedback
- [ ] Ogni crash, promemoria perso o proposta confusa è un'issue, descritta senza contenuto
- [ ] Il risultato aggiorna R-20, R-21 e R-22 nel [registro dei rischi](../../risk-register.md)
