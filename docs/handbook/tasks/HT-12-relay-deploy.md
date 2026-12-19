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
4. Da fuori casa controlla che `https://<nome>/v1/circles` risponda `405` a una richiesta GET.
5. Programma il backup del volume `regia-relay` (contiene solo testo cifrato e l'elenco dei dispositivi).

## Comandi

```sh
sh backend/relay/deploy.sh

# Backup: ferma il relay per qualche secondo, così il database è coerente.
docker stop regia-relay && docker cp regia-relay:/data ~/regia-relay-backup-$(date +%F); docker start regia-relay
```

## Evidenze da conservare

- Versione dell'immagine (commit del repo) e data
- Esito del controllo al punto 4

## Criteri di accettazione

- [ ] HTTPS valido raggiungibile da rete mobile
- [ ] La porta 8787 non è raggiungibile da fuori
- [ ] Nessun log di accesso con indirizzi o percorsi oltre il necessario
- [ ] La chiave di creazione non è nel repo né in una chat

## Dove finisce il risultato

Commento sull'issue, secondo il [protocollo di handoff](../handoff.md). Nessun nome di dominio nel repo.

## Se ti blocchi

Commenta con `needs-owner` e allega l'errore, senza chiavi né indirizzi.
