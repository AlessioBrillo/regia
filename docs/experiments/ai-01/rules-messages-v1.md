# AI-01: the message set `messages-v1`

Date frozen: 2026-12-24, before any change to the rules it measures. Status: **frozen**; a change is a new file.

The golden set `intent-v1` resembles the rules it scores (117/124). This set asks the question a person has: a message
pasted from a chat, does it become the right thing to do? It measures the rules now (MVP-10) and the models later.

## Set

[`golden/messages-v1.jsonl`](golden/messages-v1.jsonl): 80 synthetic Italian messages, `now` fixed at Monday 2026-11-16
09:00 +01:00. 40 are for correcting the rules (`tune`), 40 are kept aside (`held`): the test prints only their totals,
and nobody opens their single results before the rules are finished.

`parts` lists what the app should show, in order. An empty part is a note without a date.

| Field | Meaning |
|---|---|
| `day`, `time` | What the message says. A day alone stays without a time: the app then offers 09:00 and says so |
| `chosen` | `day` or `month`: the message leaves it out; the app proposes the next one to come and says it chose it |
| `ask` | The message has two readings; the app asks. If it already shows a day, it is this one |
| `items` | What goes to the shopping list |

A range ("dalle 16 alle 19") is its start. "Cena alle 8" is 20:00. "Alle 4", "alle 5" ask morning or afternoon.

## Score

- **Pass:** same number of parts, and every part equal to the expected one. An `ask` passes when it is asked.
- **Confident wrong time:** a day and time proposed without a doubt that no part of the message says. Gate: zero.
- **Exit for the rules:** on `held`, zero confident wrong times and at least 32 of 40. Below that the rules stop
  growing and the rest is left to a model (ADR-008, ADR-009).

Command: `cargo test -p regia-spike-ai01 --test messages -- --nocapture`

## Results

| Date | Rules | `tune` | `held` | Confident wrong times |
|---|---|---|---|---|
| 2026-12-24 | `norm-1 + pm-1 + recur-2 + r0-rules-1`, `parts-1`, `list-2` | 13/40 | 13/40 | 5 and 6 |
| 2026-12-24 | `norm-1 + msg-1 + recur-2`, `parts-2`, `list-2` | 40/40 | 33/40 | 0 and 0 |

The exit is met, and the rules stop growing here. `held` was scored once, when they were finished, and its misses were
not looked at. One word is not blind: "fra due giorni" is in `held`, and "fra" was added because "fra due giorni alle
10" would otherwise have become today. R0 is unchanged: 117/124 on `intent-v1`.

## Limits

One author wrote the messages and the rules, and 26 of the `tune` messages were chosen because they looked hard. The
numbers compare versions and models; they do not say how often the app is right in a real home.
