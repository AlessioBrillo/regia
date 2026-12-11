# Handbook del collaboratore

Questa cartella è la parte **versionata** del materiale per chi entra nel progetto. Il paper di benvenuto, in linguaggio semplice, ha una [sorgente versionata](paper.md) da incollare in un Google Doc o esportare in PDF: (link al Doc non ancora pubblicato). Se i due testi dissentono, **vale questo repo**: il Doc spiega, qui sono le regole.

## Stato

Regìa è al gate G1. Non esiste ancora un prodotto utilizzabile: le prove si fanno sugli eseguibili degli spike (`spikes/`) e sugli esempi di `core/domain`. Non cercare un'app da provare: non c'è.

## Ruolo

Il ruolo è **maintainer part-time** (2-4 ore a settimana). Le decisioni architetturali restano agli ADR accettati con evidenze: una prova produce evidenza, non ratifica una scelta.

## Indice

- [Paper di benvenuto](paper.md): testo semplice da incollare nel Google Doc o esportare in PDF
- [Protocollo di handoff](handoff.md): come passa il lavoro tra agente e persona, e dove finiscono i risultati
- [Rubrica per la valutazione AI](human-eval-rubric.md): come giudicare le risposte del modello
- [Task pronte](tasks/0000-template.md): modello e schede assegnabili; [HT-06](tasks/HT-06-slice-demo.md) è la demo di cattura e query citata, [HT-07](tasks/HT-07-act-demo.md) estende la catena fino all'audit, [HT-08](tasks/HT-08-audit-reminders.md) verifica le viste read-only di audit e reminder, [HT-09](tasks/HT-09-voice-capture.md) prova la cattura vocale con la propria voce, [HT-10](tasks/HT-10-mvp-daily-use.md) è l'uso quotidiano di MVP-1 sul telefono per 14 giorni, [HT-11](tasks/HT-11-tester-trial.md) è la prova di MVP-2 da parte di altre persone
- [Installare Regìa su Android](install-android.md): guida per chi prova l'app
- [Checklist pilota G3](g3/checklist.md): materiale per partecipanti; la parte sui dati reali è ancora da decidere

## Regole che non si discutono

1. **Solo dati sintetici** finché il punto G3 non è deciso. Nessun dato personale in issue, PR, fixture, log o prompt.
2. Ogni numero riportato deve avere un comando, le versioni degli strumenti e il RAW grezzo.
3. Un errore di policy è `deny`: non trasformare un errore in un permissivo.
4. Le scelte aperte (sync engine, MLS, Cedar (in prova, ADR-005), Temporal, client framework, provider AI) non si chiudono a voce: servono un esperimento e un ADR.
5. Ogni commit è firmato con GPG (configurazione di default della macchina) e porta `Signed-off-by` (`git commit -s`).

## Primo giorno

1. Leggi [CONTRIBUTING.md](../../CONTRIBUTING.md) e il paper esterno.
2. Prendi la card `HT-01` in `docs/handbook/tasks/`.
3. Segui la card, non improvvisare: se manca qualcosa, apri un'issue e chiedi.

## Se il paper e il repo non concordano

Aggiorna il repo e segnala la differenza: il paper esterno si aggiorna dopo, non prima.
