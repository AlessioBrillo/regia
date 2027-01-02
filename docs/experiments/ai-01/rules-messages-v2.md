# AI-01: the message set `messages-v2`

Date frozen: 2026-12-28, before the prompt `m2` and before any run. Status: **frozen**; a change is a new file.

`messages-v1` asked a model for dates, and small ones cannot count days. Here a model only finds things: it copies the words
that say when, and code computes the date with the rules the app has. The rules alone are measured on the same set.

## Set

[`golden/messages-v2.jsonl`](golden/messages-v2.jsonl): 80 invented chat messages, `now` fixed at Monday 2026-11-16, 09:00
+01:00; 40 to work on (`tune`), 40 kept aside (`held`, only totals are printed). Fields as in
[`messages-v1`](rules-messages-v1.md), and:

| Field | Meaning |
|---|---|
| `event` | It happens at a time: an appointment. Absent: something to do |
| `who` | The member it is for, among Mamma, Luca and Anna |

## Score

- **Pass:** the same number of parts, each with the expected day, time, `chosen`, `ask` and items (capitals aside). `event`
  and `who` are counted apart and shown, not gated: a tap corrects them.
- **Confident wrong time:** as in `messages-v1`. Gate: zero.
- **Exit for a model:** on `held`, zero confident wrong times, at least 36 of 40, and more than the rules. A model on the
  phone must also answer within 5 seconds there.
- **Refused:** an answer that is not the agreed shape, or whose `text` or `when` is not in the message, is a miss.

## Candidates

The rules; `mistral-small-2603` on the EU endpoint; Gemma 4 E2B, first on the desktop. If none passes, the rules stay and
nothing is built (roadmap, MVP-11 step 6).

## Limits

One author wrote rules and messages. Several readings are a matter of taste ("il pacco si ritira fino a sabato alle 12");
they are the same for everyone measured.

## Results

| Date | Reader | `tune` | `held` | Confident wrong times | `event` / `who` right on `held` |
|---|---|---|---|---|---|
| 2026-12-28 | rules of the app (`parts-2`, `norm-1 + msg-1 + recur-2`, `list-2`, `appt-1`) | 22/40 | 24/40 | 0 and 0 | 20 / 32 of 40 |
| 2027-01-02 | rules of the app (`parts-2`, `norm-1 + msg-2 + recur-2`, `list-3`, `appt-1`) | 28/40 | 24/40 | 0 and 0 | 20 / 32 of 40 |

On messages nobody wrote the rules for, the rules understand 24 of 40, not the 33 of `messages-v1`: they never say a wrong time
for sure, but they miss a part, an item or the day more often than that set showed. A model has room to help.

The 2027-01-02 change added shopping words ("servono", "manca il", "aggiungi alla lista", "prendi" at the
supermarket) and times without "alle", read from the `tune` misses. The `held` total did not move: on messages the
change did not look at, no gain is shown. Most `tune` misses left are one message split into two notes.

- **Mistral Small, EU:** not run. The account still answers `402 billing_no_api_budget_configured` (2026-12-27).
- **Gemma 4 E2B:** not run. The desktop had under 1 GB of memory free, shared with other projects.
