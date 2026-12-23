//! `norm-1`: spoken numbers to digits, run before R0 on a speech-to-text transcript.
//!
//! Speech-to-text writes "domani alle dieci e mezza"; R0 (`r0-rules-1`, frozen for AI-01 increment 1) reads digits
//! only. This pass rewrites a number phrase only right after `alle`/`all'`/`at` (a time) or `tra`/`in` (a delay), so
//! "tre mele" or "in the afternoon" stay untouched. Every other word keeps its bytes. R0 itself is not changed.
//!
//! A time from 1 to 6 with no period word stays a bare hour, so R0 still asks "am or pm". A period word ("del
//! pomeriggio", "di sera", "in the afternoon", "in the evening") moves an hour before 12 to the afternoon.
// ponytail: closed word lists, enough for short Italian and English voice notes. No "meno un quarto", "quarter to",
// ordinals or dates in words ("il venti del mese"): those reach R0 unchanged and it asks or proposes nothing.

/// Version carried next to R0's own version wherever a normalised proposal is shown or stored.
pub const VERSION: &str = "norm-1";

pub(crate) const IT_UNITS: [&str; 20] = [
    "zero",
    "uno",
    "due",
    "tre",
    "quattro",
    "cinque",
    "sei",
    "sette",
    "otto",
    "nove",
    "dieci",
    "undici",
    "dodici",
    "tredici",
    "quattordici",
    "quindici",
    "sedici",
    "diciassette",
    "diciotto",
    "diciannove",
];
pub(crate) const EN_UNITS: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
/// Tens from 20 to 50, with the Italian elided stem used before `uno` and `otto` ("ventuno", "trentotto").
const TENS: [(&str, &str, &str); 4] = [
    ("venti", "vent", "twenty"),
    ("trenta", "trent", "thirty"),
    ("quaranta", "quarant", "forty"),
    ("cinquanta", "cinquant", "fifty"),
];

/// 0..=59 from one word: "dieci", "ventitré", "twenty-five", "una", "7".
fn word_value(w: &str) -> Option<u32> {
    if !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit()) {
        return w.parse().ok().filter(|n| *n < 60);
    }
    let w = w.replace(['é', 'è'], "e");
    if matches!(w.as_str(), "un" | "una") {
        return Some(1);
    }
    let unit =
        |s: &str| (0u32..20).find(|&i| IT_UNITS[i as usize] == s || EN_UNITS[i as usize] == s);
    if let Some(n) = unit(&w) {
        return Some(n);
    }
    for (t, (it, it_elided, en)) in (2u32..).zip(TENS) {
        if w == it || w == en {
            return Some(t * 10);
        }
        for stem in [it, it_elided] {
            if let Some(rest) = w.strip_prefix(stem)
                && let Some(n @ 1..=9) = unit(rest)
            {
                return Some(t * 10 + n);
            }
        }
        if let Some(rest) = w.strip_prefix(en).and_then(|r| r.strip_prefix('-'))
            && let Some(n @ 1..=9) = unit(rest)
        {
            return Some(t * 10 + n);
        }
    }
    None
}

/// A number at `i`, with "twenty five" written as two words: `(value, words used)`.
fn number(words: &[String], i: usize) -> Option<(u32, usize)> {
    let n = word_value(words.get(i)?)?;
    if n >= 20
        && n % 10 == 0
        && let Some(u @ 1..=9) = words.get(i + 1).and_then(|w| word_value(w))
    {
        return Some((n + u, 2));
    }
    Some((n, 1))
}

/// `(hour, minute, words used)` of a time starting at `i`.
fn time_at(words: &[String], i: usize) -> Option<(u32, u32, usize)> {
    let w = |j: usize| words.get(j).map_or("", String::as_str);
    // "half past ten", "quarter past ten"
    let past = match (w(i), w(i + 1)) {
        ("half", "past") => Some((30, 2)),
        ("quarter", "past") => Some((15, 2)),
        ("a", "quarter") if w(i + 2) == "past" => Some((15, 3)),
        _ => None,
    };
    if let Some((m, used)) = past {
        let (h, n) = number(words, i + used)?;
        return (h < 24).then_some((h, m, used + n));
    }
    let (h, mut used) = number(words, i)?;
    if h >= 24 {
        return None;
    }
    let mut m = 0;
    match (w(i + used), w(i + used + 1), w(i + used + 2)) {
        ("e", "mezza" | "mezzo", _) => (m, used) = (30, used + 2),
        ("e", "un", "quarto") => (m, used) = (15, used + 3),
        ("e", _, _) => {
            if let Some((n, k)) = number(words, i + used + 1) {
                (m, used) = (n, used + 1 + k);
            }
        }
        ("o'clock", _, _) => used += 1,
        _ => {
            if let Some((n, k)) = number(words, i + used)
                && n >= 10
            {
                // "ten thirty", "nine fifteen": a minute count of 10 or more, never "ten two".
                (m, used) = (n, used + k);
            }
        }
    }
    Some((h, m, used))
}

fn pm_after(words: &[String], i: usize) -> bool {
    let w = |j: usize| words.get(j).map_or("", String::as_str);
    matches!(
        (w(i), w(i + 1), w(i + 2)),
        ("del" | "di" | "nel", "pomeriggio", _)
            | ("di" | "della", "sera", _)
            | ("in", "the", "afternoon" | "evening")
            | ("pm" | "p.m.", _, _)
    )
}

/// The word part of a token, lowercased: "dieci." -> "dieci", "All'una" -> "all'una".
fn core(token: &str) -> String {
    token
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
        .replace('’', "'")
        .to_lowercase()
}

/// Byte spans of the whitespace-separated tokens of `text`.
fn spans(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        match (c.is_whitespace(), start) {
            (true, Some(s)) => {
                out.push((s, i));
                start = None;
            }
            (false, None) => start = Some(i),
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push((s, text.len()));
    }
    out
}

/// Rewrites spoken numbers after a time or delay cue as digits; see the module docs.
///
/// Only the number words are replaced: every other byte, whitespace and punctuation included, is kept.
#[must_use]
pub fn normalise(text: &str) -> String {
    let spans = spans(text);
    let mut words: Vec<String> = spans.iter().map(|&(s, e)| core(&text[s..e])).collect();
    // (start, end, replacement) in text order
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let (is_time, from, elided) = match words[i].as_str() {
            "alle" | "at" => (true, i + 1, false),
            "tra" | "in" => (false, i + 1, false),
            // "all'una" is "at one": read what follows the article as the time.
            w if w.starts_with("all'") && w.len() > "all'".len() => {
                let rest = w["all'".len()..].to_owned();
                words[i] = rest;
                (true, i, true)
            }
            _ => {
                i += 1;
                continue;
            }
        };
        let parsed = if is_time {
            time_at(&words, from).map(|(h, m, used)| {
                let h = if h < 12 && pm_after(&words, from + used) {
                    h + 12
                } else {
                    h
                };
                let t = if m == 0 {
                    h.to_string()
                } else {
                    format!("{h}:{m:02}")
                };
                (t, used)
            })
        } else {
            number(&words, from).map(|(n, used)| (n.to_string(), used))
        };
        // Digits already written as digits are left alone: a typed note keeps its exact bytes.
        let spoken = |used: usize| {
            words[from..from + used]
                .iter()
                .any(|w| w.parse::<u32>().is_err())
        };
        match parsed {
            Some((value, used)) if spoken(used) => {
                let (last_start, last_end) = spans[from + used - 1];
                let last = &text[last_start..last_end];
                let end = last_start + last.trim_end_matches(|c: char| !c.is_alphanumeric()).len();
                let start = spans[from].0;
                let value = if elided {
                    let upper = text[start..].starts_with('A');
                    format!("{} {value}", if upper { "Alle" } else { "alle" })
                } else {
                    value
                };
                edits.push((start, end, value));
                i = from + used;
            }
            _ => i += 1,
        }
    }
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (start, end, value) in edits {
        out.push_str(&text[at..start]);
        out.push_str(&value);
        at = end;
    }
    out.push_str(&text[at..]);
    out
}

#[cfg(test)]
mod tests {
    use super::normalise;

    #[test]
    fn spoken_times_and_delays_become_digits() {
        for (spoken, written) in [
            (
                "Ricordami di chiamare il dentista domani alle dieci",
                "Ricordami di chiamare il dentista domani alle 10",
            ),
            ("domani alle dieci e mezza", "domani alle 10:30"),
            ("domani alle nove e un quarto.", "domani alle 9:15."),
            ("martedì alle quindici", "martedì alle 15"),
            ("sabato alle ventitré", "sabato alle 23"),
            (
                "domani alle tre del pomeriggio",
                "domani alle 15 del pomeriggio",
            ),
            ("domani all'una", "domani alle 1"),
            (
                "Tra due ore devo ritirare il pacco",
                "Tra 2 ore devo ritirare il pacco",
            ),
            ("tra dieci giorni", "tra 10 giorni"),
            (
                "call the dentist tomorrow at ten",
                "call the dentist tomorrow at 10",
            ),
            ("tomorrow at ten thirty", "tomorrow at 10:30"),
            ("tomorrow at half past nine", "tomorrow at 9:30"),
            (
                "on Tuesday at three in the afternoon",
                "on Tuesday at 15 in the afternoon",
            ),
            ("In two hours I need to", "In 2 hours I need to"),
            ("in twenty five days", "in 25 days"),
            ("tra ventuno giorni", "tra 21 giorni"),
        ] {
            assert_eq!(normalise(spoken), written, "{spoken}");
        }
    }

    #[test]
    fn everything_else_keeps_its_bytes() {
        for same in [
            "Comprare tre mele e due pere",
            "Remind me in the afternoon",
            "domani alle 10:30",
            "alle 3pm",
            "Tra   poco,  davvero",
            "at twenty five past",
            "at",
            "",
        ] {
            assert_eq!(normalise(same), same);
        }
        assert_eq!(normalise("Domani  alle tre!"), "Domani  alle 3!");
    }
}
