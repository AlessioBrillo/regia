# ASK-01: the question set `ask-v1`

Date frozen: 2026-12-27, before any code that answers. Status: **frozen**; a change is a new file.

Can code alone, on the phone, answer what a person asks about their own notes? The answer is always notes that exist,
never a sentence made up (report §5.2, ADR-011).

## Set

[`ask-v1.jsonl`](../../../core/app/tests/fixtures/ask-v1.jsonl): 40 synthetic questions, 38 in Italian and 2 in
English, over one made-up store ([`ask.rs`](../../../core/app/tests/ask.rs)): 13 notes and appointments, open, done,
late and undated, three of them of other members, and three shopping items. `now` is Monday 2026-11-16, 09:00 +01:00.
`want` names the notes to show; an empty list is a right answer too ("Sono libero mercoledì?").

What the set decides about words that can be read in two ways:

- "ho", "devo" are this person's: their own notes and what is everyone's. "abbiamo", or no verb, is the whole family.
- Today includes what is late, as on the home page; a part of today does not.
- "Cosa ho fatto" is notes done; purchases are listed only when buying is named. A weekday is then the last one.

## Score

- **Pass:** exactly the wanted notes, in any order.
- **Wrong attribution:** a note shown for a person or a time that the question does not ask about. Gate: zero.
- **Exit:** at least 34 of 40, zero wrong attributions. Below that the feature is not merged and the owner is asked.

## Limits

One author wrote the questions, the store and the rules. The number compares versions; it does not say how often the app
is right in a real home.

## Results

| Date | Rules | Pass | Wrong attributions |
|---|---|---|---|
| 2026-12-27, first run | `ask-1` | 39/40 | 1: "sabato" ends like a past participle, so "Cosa abbiamo sabato?" listed what was done |
| 2026-12-27 | `ask-1`, a weekday is never a verb | 40/40 | 0 |

The exit is met. After the first run the set is no longer blind: a later change needs new questions.
