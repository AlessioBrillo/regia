//! One sentence, several things (`parts-1`, MVP-5a): "domani alle 9 chiamare l'idraulico, compra latte e pane, Marco
//! ritira il pacco venerdì" is read as three parts, each a verbatim stretch of the input (AR-06), each reviewed on its
//! own by the existing note flow. Nothing here stores or confirms anything.
//!
//! A stretch ends at `. ; ! ?`, a line break or a comma followed by a space. A shopping list runs on: what follows
//! it, with no cue and no date, is more items ("compra latte, pane, uova"). A date alone, in at most four words,
//! belongs to the neighbouring note ("chiamare il dentista, domani alle dieci").
//! `ponytail:` closed rules for short Italian and English notes: "compra latte, Marco ritira il pacco" reads
//! "Marco ritira il pacco" as an item (the person edits the list before it is filed). A model replaces this with AI-01.

use time::OffsetDateTime;

use crate::{
    due::{Due, propose_due, recurs},
    list::propose_items,
};

/// Version of these rules, shown next to the proposal.
pub const RULES: &str = "parts-1";

/// A date alone is this short at most.
const SHORT_DATE: usize = 4;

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
    dated: bool,
    words: usize,
}

/// Splits `text` into parts. A note with nothing to split returns one part, the whole trimmed text.
/// `names` are the other members of the family; a part is assigned only when exactly one of them is named in it.
#[must_use]
pub fn split_parts(text: &str, names: &[String], now: OffsetDateTime) -> Vec<Part> {
    let mut parts: Vec<Stretch> = Vec::new();
    for (start, end) in stretches(text) {
        let s = &text[start..end];
        let list = propose_items(s).is_some();
        let dated = dated(s, now);
        let next = Stretch {
            start,
            end,
            list,
            dated,
            words: s.split_whitespace().count(),
        };
        match parts.last_mut() {
            Some(prev) if joins(prev, &next) => {
                prev.end = next.end;
                prev.dated |= next.dated;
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

/// Whether the rules read a day in `s`, or a repetition: both make a note, never one more item of a list. R0 wants a task around a date, so a bare "domani alle dieci" is tried
/// behind a verb; a lone word ("pane") is then not a date, where raw R0 would ask what it is.
fn dated(s: &str, now: OffsetDateTime) -> bool {
    let day = |d: Due| matches!(d, Due::At { .. } | Due::Day { .. });
    recurs(s) || day(propose_due(s, now)) || day(propose_due(&format!("chiamare {s}"), now))
}

fn joins(prev: &Stretch, next: &Stretch) -> bool {
    if next.list {
        return false;
    }
    if prev.list {
        return !next.dated;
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
    fn blank_or_plain_text_is_at_most_one_part() {
        assert!(texts("  ,  ;\n", &[]).is_empty());
        assert_eq!(texts("Comprare latte e pane", &[]).len(), 1);
    }
}
