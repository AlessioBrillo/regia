# HT-13 — La famiglia usa Regìa per 14 giorni

| Campo | Valore |
|---|---|
| ID | HT-13 |
| Area | MVP-3 ("La famiglia in regìa"): prima prova con persone che condividono |
| Tempo massimo | owner: 1 h di avvio; partecipanti: 2 min al giorno per 14 giorni, 10 min di questionario |
| Stato | bloccata da HT-12 (relay) |
| Issue | da aprire con template `Human task` |

## Perché serve una persona

Nessun test dice se l'ingresso col codice si capisce, se due persone si fidano della lista condivisa e se sanno
cosa vede l'altro.

## Obiettivo

Da 2 a 5 persone informate, ognuna col proprio Android 8+, condividono spesa e promemoria per 14 giorni. Si misura
quanto funziona, mai cosa scrivono.

## Input e prerequisiti

- HT-12 completata
- APK di release firmato con la chiave dell'owner e [guida di installazione](../install-android.md)
- Dati solo dei partecipanti; impegni di casa ammessi, anche visite, scuola e bollette (decisione del
  2026-12-24); niente referti o diagnosi, password, numeri di conto o di carta, documenti d'identità
- Detto prima di entrare: cosa diventa visibile agli altri (spesa, promemoria assegnati e impegni non «solo per me»), che cosa resta sul
  telefono, che chi viene rimosso tiene ciò che ha già ricevuto

## Procedura

1. L'owner crea la famiglia e manda un invito a ciascuno; confronta a voce il codice di 8 cifre prima di approvare.
2. Ognuno usa l'app come vuole. Almeno una volta: un articolo aggiunto da uno e comprato da un altro, un
   promemoria assegnato, un momento senza rete.
   Anche un impegno di tutta la famiglia, poi spostato: tutti devono ricevere l'avviso alla nuova ora.
3. Il primo giorno l'owner fa gestire la famiglia anche a un altro adulto. Al giorno 7 l'owner rimuove un partecipante consenziente e lo fa rientrare con un nuovo invito.
4. Al giorno 14 il questionario; l'owner riporta le risposte senza nomi e chiude l'issue.

## Questionario (anonimo)

| Domanda | Risposta |
|---|---|
| L'ingresso col codice è stato chiaro? | 1-5 |
| Sapevi cosa vedevano gli altri e cosa no? | sì / no |
| Cose aggiunte da altri arrivate in ritardo o mai | numero |
| Promemoria assegnati arrivati in tempo / in ritardo / mai | tre numeri |
| Avvisi "cambiato da due persone" visti, e se chiari | numero, 1-5 |
| Liste diverse tra due telefoni dopo aver sincronizzato | numero |
| Crash o errori (descritti senza contenuto) | testo breve |
| Cosa ti è mancato di più? | testo breve, senza dati personali |

## Limiti noti

- La sincronizzazione è immediata con l'app aperta; ad app chiusa avviene circa ogni 15 minuti, o più tardi se il
  telefono risparmia batteria. Un promemoria assegnato suona solo dopo che il telefono lo ha ricevuto.
- Un telefono perso rientra con un nuovo invito e riceve spesa e promemoria condivisi; le note tornano solo dal backup cifrato della persona (MVP-5b), con il suo codice.

## Criteri di accettazione

- [ ] Almeno 2 persone oltre all'owner hanno compilato il questionario
- [ ] Nessun dato personale nel repo, nelle issue o nei messaggi
- [ ] Ogni perdita di dati, lista divergente o promemoria mancato è un'issue, descritta senza contenuto
- [ ] Il risultato aggiorna R-23..R-26 nel [registro dei rischi](../../risk-register.md)
