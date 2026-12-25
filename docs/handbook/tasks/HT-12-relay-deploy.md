# HT-12 — Mettere in funzione il relay della famiglia

| Campo | Valore |
|---|---|
| ID | HT-12 |
| Area | MVP-3 ("La famiglia in regìa"): server self-hosted sul box Arch |
| Tempo massimo | 1 h |
| Stato | pronta |
| Issue | da aprire con template `Human task` |

## Perché serve una persona

Servono un nome di dominio, l'apertura di una porta e l'accesso al box: cose che solo l'owner ha.

## Obiettivo

I telefoni raggiungono `https://<nome>/` anche fuori casa e l'app riesce a creare la famiglia.

## Input e prerequisiti

- Box Arch con Docker e Caddy
- Un nome DNS che punta al box, porte 80 e 443 raggiungibili (senza IP pubblico serve un tunnel)
- [`backend/relay`](../../../backend/relay/Dockerfile) e il suo `Caddyfile.example`

## Procedura

1. Sul box, nella copia del repo: `git pull`, poi `sh backend/relay/deploy.sh`. Lo script genera la chiave di
   creazione se manca (`~/.regia-relay-key`), costruisce l'immagine, avvia il relay solo su `127.0.0.1:8787` e
   controlla che risponda. Per aggiornare si rilancia: chiave e dati restano.
2. Copia la chiave nel gestore di password, non nel repo.
3. Aggiungi il blocco di `backend/relay/Caddyfile.example` con il tuo nome e ricarica Caddy.
4. Da fuori casa controlla che `https://<nome>/health` risponda `200`. Fallo controllare ogni pochi minuti anche a un
   servizio di monitoraggio a tua scelta: `503` vuol dire che il database non risponde o che l'ultima copia giornaliera
   non è riuscita (di solito, disco pieno). La risposta è solo un numero: non dice nulla delle famiglie.
5. Il relay tiene da solo una copia al giorno, per sette giorni, accanto al database (`relay.db.copy-0` … `-6`: solo
   testo cifrato e l'elenco dei dispositivi). Programma una copia di quei file **fuori** dal server.

## Comandi

```sh
sh backend/relay/deploy.sh

# Copia fuori dal volume: i file sono sempre interi, il relay resta acceso.
docker cp regia-relay:/data ~/regia-relay-backup-$(date +%F)

# Ripristino della copia più recente (qui la 3). Mai rimettere il file a mano: i telefoni ignorerebbero le modifiche
# nuove. Dopo, in un paio di sincronizzazioni, il telefono di chi gestisce rimuove di nuovo chi aveva rimosso e
# ripubblica tutto.
# Una famiglia eliminata dopo quella copia torna sul server (cifrata, senza telefoni): sparisce dopo 12 mesi.
docker stop regia-relay
docker run --rm -v regia-relay:/data --entrypoint sh regia-relay:latest -c \
  'set -e; cd /data; mkdir old; for f in relay.db relay.db-wal relay.db-shm; do [ ! -e $f ] || mv $f old/; done
   regia-relay restore /data/relay.db.copy-3'
docker start regia-relay
# Quando tutto funziona, cancella /data/old: contiene ancora i dati di prima.
```

## Evidenze da conservare

- Versione dell'immagine (commit del repo) e data
- Esito del controllo al punto 4

## Criteri di accettazione

- [ ] HTTPS valido raggiungibile da rete mobile
- [ ] La porta 8787 non è raggiungibile da fuori
- [ ] Nessun log di accesso con indirizzi o percorsi oltre il necessario
- [ ] Una copia ripristinata su un secondo relay di prova, e una modifica arrivata da un telefono all'altro
- [ ] La chiave di creazione non è nel repo né in una chat

## Dove finisce il risultato

Commento sull'issue, secondo il [protocollo di handoff](../handoff.md). Nessun nome di dominio nel repo.

## Se ti blocchi

Commenta con `needs-owner` e allega l'errore, senza chiavi né indirizzi.
