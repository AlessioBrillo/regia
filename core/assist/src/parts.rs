//! One sentence, several things (`parts-2`, MVP-5a): "domani alle 9 chiamare l'idraulico, compra latte e pane, Marco
//! ritira il pacco venerdì" is read as three parts, each a verbatim stretch of the input (AR-06), each reviewed on its
//! own by the existing note flow. Nothing here stores or confirms anything.
//!
//! A stretch ends at `. ; ! ?`, a line break or a comma followed by a space. A shopping list runs on: what follows
//! it, with no cue and no date, is more items ("compra latte, pane, uova"). A date alone, in at most four words,
//! belongs to the neighbouring note ("chiamare il dentista, domani alle dieci"), and so does a time that follows a
//! day ("giovedì uscita didattica, ritrovo ore 8:15"). A verb ends a list ("compra il latte e chiama la nonna"). A
//! greeting on its own is not a part.
//! `ponytail:` closed rules for short Italian and English notes: "compra latte, Marco ritira il pacco" reads
//! "Marco ritira il pacco" as an item (the person edits the list before it is filed). A model replaces this with AI-01.

use time::OffsetDateTime;

use crate::{due::recurs, list::propose_items, message::says, normalise::normalise};

/// Version of these rules, shown next to the proposal.
pub const RULES: &str = "parts-2";

/// A date alone is this short at most.
const SHORT_DATE: usize = 4;
/// What a message opens or closes with, alone in its stretch.
const GREETINGS: [&str; 18] = [
    "ciao",
    "salve",
    "buongiorno",
    "buonasera",
    "ehi",
    "ragazzi",
    "ragazze",
    "a",
    "tutti",
    "tutte",
    "grazie",
    "mille",
    "scusa",
    "scusate",
    "hi",
    "hello",
    "hey",
    "thanks",
];
/// Orders that start another thing to do after a list; the infinitives are read by their ending.
const ORDERS: [&str; 13] = [
    "chiama",
    "telefona",
    "porta",
    "paga",
    "prenota",
    "prendi",
    "ritira",
    "ricorda",
    "ricordati",
    "manda",
    "scrivi",
    "passa",
    "prepara",
];
/// Things to buy that end like an infinitive.
const NOT_VERBS: [&str; 4] = ["bicchiere", "polvere", "cantiere", "paniere"];

/// One stretch of the input and the member it names, if exactly one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// Verbatim stretch of the input.
    pub text: String,
    /// Index into the `names` given to [`split_parts`], and the verbatim words that name them (not for a list).
    pub assignee: Option<(usize, String)>,
}

struct Stretch {
    start: usize,
    end: usize,
    list: bool,
    /// A day, a time or a repetition is read in it.
    dated: bool,
    /// Whether it says a day, and whether it says a time.
    says: (bool, bool),
    /// It starts with something to do.
    verb: bool,
    words: usize,
}

/// Splits `text` into parts. A note with nothing to split returns one part, the whole trimmed text.
/// `names` are the other members of the family; a part is assigned only when exactly one of them is named in it.
#[must_use]
pub fn split_parts(text: &str, names: &[String], now: OffsetDateTime) -> Vec<Part> {
    let mut parts: Vec<Stretch> = Vec::new();
    for (start, end) in stretches(text)
        .into_iter()
        .flat_map(|(start, end)| tasks(text, start, end))
    {
        let s = &text[start..end];
        let list = propose_items(s).is_some();
        let (day, time) = says(&normalise(s), now);
        let dated = day || time || recurs(s);
        let said = words(s);
        if !list && !dated && said.iter().all(|(_, _, w)| GREETINGS.contains(&w.as_str())) {
            continue;
        }
        let next = Stretch {
            start,
            end,
            list,
            dated,
            says: (day, time),
            verb: said.first().is_some_and(|(_, _, w)| is_verb(w)),
            words: s.split_whitespace().count(),
        };
        match parts.last_mut() {
            Some(prev) if joins(prev, &next) => {
                prev.end = next.end;
                prev.dated |= next.dated;
                prev.says.0 |= next.says.0;
                prev.says.1 |= next.says.1;
                prev.words += next.words;
            }
            _ => parts.push(next),
        }
    }
    parts
        .iter()
        .map(|p| {
            let s = &text[p.start..p.end];
            Part {
                text: s.to_owned(),
                assignee: if p.list { None } else { named(s, names) },
            }
        })
        .collect()
}

/// A list followed by something to do is two stretches: "compra il latte | chiama la nonna".
fn tasks(text: &str, start: usize, end: usize) -> Vec<(usize, usize)> {
    let s = &text[start..end];
    let said = words(s);
    let cut = said.windows(3).find(|w| {
        matches!(w[1].2.as_str(), "e" | "ed" | "and")
            && is_verb(&w[2].2)
            && propose_items(&s[..w[0].1]).is_some()
    });
    match cut {
        Some(w) => vec![(start, start + w[0].1), (start + w[2].0, end)],
        None => vec![(start, end)],
    }
}

/// An infinitive, with or without a pronoun ("chiamare", "portarlo"), or a known order. Lower-case word.
pub(crate) fn is_verb(w: &str) -> bool {
    let infinitive = |w: &str, ends: [&str; 3]| ends.iter().any(|e| w.ends_with(e));
    ORDERS.contains(&w)
        || w.len() > 4 && infinitive(w, ["are", "ere", "ire"]) && !NOT_VERBS.contains(&w)
        || ["lo", "la", "li", "le", "ci", "mi", "gli"]
            .iter()
            .filter_map(|p| w.strip_suffix(p))
            .any(|w| w.len() > 4 && infinitive(w, ["ar", "er", "ir"]))
}

fn joins(prev: &Stretch, next: &Stretch) -> bool {
    if next.list {
        return false;
    }
    if prev.list {
        return !next.dated && !next.verb;
    }
    // "giovedì uscita didattica, ritrovo ore 8:15": the time of that day.
    if (prev.says, next.says) == ((true, false), (false, true)) {
        return true;
    }
    // Two notes: a short date alone goes with the other one, which has none.
    match (prev.dated, next.dated) {
        (true, false) => prev.words <= SHORT_DATE,
        (false, true) => next.words <= SHORT_DATE,
        _ => false,
    }
}

/// Trimmed byte ranges of the stretches, never empty.
fn stretches(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let next_blank = chars.peek().is_none_or(|&(_, n)| n.is_whitespace());
        let ends = match c {
            ';' | '\n' => true,
            ',' | '.' | '!' | '?' => next_blank,
            _ => false,
        };
        if ends {
            push(&mut out, text, start, i);
            start = i + c.len_utf8();
        }
    }
    push(&mut out, text, start, text.len());
    out
}

fn push(out: &mut Vec<(usize, usize)>, text: &str, start: usize, end: usize) {
    let s = &text[start..end];
    let lead = s.len() - s.trim_start().len();
    let trimmed = s.trim();
    if !trimmed.is_empty() {
        out.push((start + lead, start + lead + trimmed.len()));
    }
}

/// The one name from `names` that `text` says, whole words and any case, with the words as written.
fn named(text: &str, names: &[String]) -> Option<(usize, String)> {
    let words = words(text);
    let mut found: Option<(usize, String)> = None;
    for (n, name) in names.iter().enumerate() {
        let wanted: Vec<String> = name.split_whitespace().map(str::to_lowercase).collect();
        if wanted.is_empty() {
            continue;
        }
        for at in 0..words.len().saturating_sub(wanted.len() - 1) {
            let hit = &words[at..at + wanted.len()];
            if hit.iter().zip(&wanted).all(|((_, _, w), x)| w == x) {
                if found.as_ref().is_some_and(|(m, _)| *m != n) {
                    return None;
                }
                let evidence = text[hit[0].0..hit[hit.len() - 1].1].to_owned();
                found.get_or_insert((n, evidence));
            }
        }
    }
    found
}

/// Alphanumeric words with their byte range and lowercase form.
fn words(text: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let mut from: Option<usize> = None;
    for (i, c) in text.char_indices() {
        match (c.is_alphanumeric(), from) {
            (true, None) => from = Some(i),
            (false, Some(s)) => {
                out.push((s, i, text[s..i].to_lowercase()));
                from = None;
            }
            _ => {}
        }
    }
    if let Some(s) = from {
        out.push((s, text.len(), text[s..].to_lowercase()));
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use time::UtcOffset;

    use super::*;

    fn texts(input: &str, names: &[&str]) -> Vec<Part> {
        let names: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
        // A fixed instant, at +01:00 like a winter morning in Italy.
        let now = OffsetDateTime::from_unix_timestamp(1_766_300_000)
            .unwrap()
            .to_offset(UtcOffset::from_hms(1, 0, 0).unwrap());
        split_parts(input, &names, now)
    }

    #[test]
    fn one_sentence_becomes_a_reminder_a_list_and_a_reminder_for_marco() {
        let input = "domani alle 9 chiamare l'idraulico, compra latte e pane, Marco ritira il pacco venerdì";
        let p = texts(input, &["Anna", "Marco"]);
        let got: Vec<&str> = p.iter().map(|x| x.text.as_str()).collect();
        assert_eq!(
            got,
            [
                "domani alle 9 chiamare l'idraulico",
                "compra latte e pane",
                "Marco ritira il pacco venerdì"
            ]
        );
        assert!(p.iter().all(|x| input.contains(&x.text)), "AR-06: verbatim");
        assert_eq!(p[0].assignee, None);
        assert_eq!(p[1].assignee, None, "a list is never assigned");
        assert_eq!(p[2].assignee, Some((1, "Marco".to_owned())));
    }

    #[test]
    fn a_list_runs_on_until_a_date_or_a_new_cue() {
        let p = texts("compra latte, pane, uova", &[]);
        assert_eq!(p.len(), 1);
        let p = texts("compra latte, pane. Chiamare Anna domani alle 9", &["Anna"]);
        assert_eq!(p.len(), 2);
        assert_eq!(p[1].assignee, Some((0, "Anna".to_owned())));
    }

    #[test]
    fn a_recurring_note_is_not_swallowed_by_a_list() {
        let p = texts(
            "compra latte e pane, portare fuori la carta ogni lunedì",
            &[],
        );
        assert_eq!(p.len(), 2, "{p:?}");
    }

    #[test]
    fn a_short_date_stays_with_its_note_in_either_order() {
        assert_eq!(
            texts("Chiamare il dentista, domani alle dieci", &[]).len(),
            1
        );
        assert_eq!(
            texts("domani alle dieci, chiamare il dentista", &[]).len(),
            1
        );
    }

    #[test]
    fn times_and_decimals_do_not_split() {
        assert_eq!(
            texts("Chiamare il dentista con 1,5 litri alle 9.30 di sera", &[]).len(),
            1
        );
    }

    #[test]
    fn a_name_must_be_a_whole_word_and_alone() {
        let p = texts("Marcovaldo porta il pane", &["Marco"]);
        assert_eq!(p[0].assignee, None);
        let p = texts("Anna e Marco portano il pane", &["Anna", "Marco"]);
        assert_eq!(p[0].assignee, None, "two members named: nobody is assumed");
        let p = texts("ricorda ad anna maria di pagare", &["Anna Maria"]);
        assert_eq!(p[0].assignee, Some((0, "anna maria".to_owned())));
    }

    #[test]
    fn a_verb_ends_a_list_and_a_thing_to_buy_does_not() {
        let got = |s: &str| {
            texts(s, &[])
                .into_iter()
                .map(|p| p.text)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            got("Compra il latte e chiama la nonna domani alle 18"),
            ["Compra il latte", "chiama la nonna domani alle 18"]
        );
        assert_eq!(
            got("compra latte, telefonare all'idraulico"),
            ["compra latte", "telefonare all'idraulico"]
        );
        for one in ["compra mele e pere", "compra piatti e polvere per il forno"] {
            assert_eq!(got(one), [one]);
        }
        assert_eq!(
            got("prendere Luca e portarlo a nuoto").len(),
            1,
            "not a list"
        );
    }

    #[test]
    fn a_greeting_is_no_part_and_a_time_follows_its_day() {
        assert_eq!(texts("Ciao a tutti! Domani niente scuola", &[]).len(), 1);
        assert!(texts("Ciao!", &[]).is_empty());
        let one = "giovedì 19 novembre uscita didattica, ritrovo ore 8:15 davanti a scuola";
        assert_eq!(texts(one, &[])[0].text, one);
    }

    #[test]
    fn blank_or_plain_text_is_at_most_one_part() {
        assert!(texts("  ,  ;\n", &[]).is_empty());
        assert_eq!(texts("Comprare latte e pane", &[]).len(), 1);
    }
}
