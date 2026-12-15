# HT-14 — La famiglia usa Regìa con l'app chiusa

| Campo | Valore |
|---|---|
| ID | HT-14 |
| Area | MVP-4 ("Regìa sempre presente"): sincronizzazione in background e luoghi della spesa |
| Tempo massimo | owner: 1 h; partecipanti: 2 min al giorno per 7 giorni, 5 min di questionario |
| Stato | bloccata da HT-12 (relay) e dall'APK 0.4.0 |
| Issue | da aprire con template `Human task` |

## Perché serve una persona

Nessun test dice quanto Android risparmia la batteria a scapito dei lavori in background, né se un avviso vicino al
negozio arriva al momento giusto per strada.

## Obiettivo

Due o più telefoni della stessa famiglia: un cambiamento fatto su uno arriva sull'altro **senza aprire l'app**, e
entrando in un luogo salvato con la spesa non vuota arriva l'avviso. Si misura il ritardo, mai cosa scrivono.

## Input e prerequisiti

- HT-12 completata e HT-13 avviata (famiglia già creata)
- APK 0.4.0+4 firmato e [guida di installazione](../install-android.md)
- Detto prima: la posizione resta sul telefono e non va al relay; Android la gestisce con i servizi di posizione
- Impostazioni Android: batteria "senza restrizioni" per Regìa e posizione "Consenti sempre" (l'app lo spiega)

## Procedura

1. Su un telefono A: assegnare un promemoria al telefono B e aggiungere due cose alla spesa. Chiudere l'app su B
   (scorrere via dalle recenti), schermo spento.
2. Annotare dopo quanti minuti B mostra l'avviso (atteso: entro ~15, Android può ritardare fino a 30-60 con il
   risparmio energetico).
3. Su B: andare in un negozio, "Aggiungi questo posto" nella scheda Spesa. Uscire a più di 300 m e rientrare con
   l'app chiusa: arriva «Sei vicino a…» con le cose in lista?
4. Riavviare B e ripetere il passo 3.
5. Dopo 24 ore con il lavoro attivo, annotare la percentuale di batteria che Android attribuisce a Regìa.

## Questionario (anonimo)

| Domanda | Risposta |
|---|---|
| Minuti tra il cambiamento su A e l'avviso su B, app chiusa | numero, per ogni prova |
| Avvisi vicino al negozio: arrivati / in ritardo / mai | tre numeri |
| Avvisi arrivati dove non c'era un negozio salvato | numero |
| Batteria attribuita a Regìa in 24 h | percentuale |
| Il testo chiedeva il permesso di posizione in modo chiaro? | 1-5 |
| Modello di telefono e versione Android | testo breve |
| Cosa ti è mancato di più? | testo breve, senza dati personali |

## Limiti noti

- Il minimo di Android per un lavoro periodico è 15 minuti: non c'è sincronizzazione immediata.
- Alcuni produttori (Xiaomi, Huawei, Samsung in risparmio energetico) fermano i lavori in background: non è un difetto
  dell'app, va registrato con il modello.
- Raggio fisso di 150 m e fino a 5 luoghi.

## Criteri di accettazione

- [ ] Almeno 2 telefoni, di 2 produttori diversi, hanno completato la procedura
- [ ] Nessun dato personale (coordinate comprese) nel repo, nelle issue o nei messaggi
- [ ] Ogni avviso mancato o fuori luogo è un'issue, descritta senza contenuto né coordinate
- [ ] Il risultato aggiorna R-27 e R-28 nel [registro dei rischi](../../risk-register.md)
