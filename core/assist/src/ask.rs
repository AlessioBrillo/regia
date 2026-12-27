//! A question about one's own notes (`ask-1`): "cosa ho giovedì?", "quando ho chiamato l'idraulico?". The rules read
//! which notes are asked for; what they say comes from the notes themselves, so an answer is never made up.
//! `shortcut:` closed word lists for short Italian and English questions, measured on `ask-v1`; the words left over are
//! searched as they are.

use time::{Date, Duration, Month, OffsetDateTime, PrimitiveDateTime, Time};

use crate::{
    message::asked_day,
    normalise::normalise,
    r0::{is_weekday, month_of, tokens},
};

/// Which notes a question asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    /// Still open: things to do and appointments.
    Open,
    /// Appointments only.
    Appointments,
    /// Things done.
    Done,
    /// The shopping list.
    ToBuy,
    /// Things bought.
    Bought,
    /// Things to do whose time has passed.
    Late,
    /// Notes without a date.
    Undated,
}

/// Whose notes a question asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    /// Anyone's.
    Anyone,
    /// This person's, and what is everyone's.
    Mine,
    /// One member's: an index into the names given.
    Member(usize),
}

/// A question as the rules read it. Times are the clock on the wall.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// Which notes.
    pub what: What,
    /// Whose.
    pub whose: Whose,
    /// From and before when, if the question says so.
    pub range: Option<(PrimitiveDateTime, PrimitiveDateTime)>,
    /// It asks about today as a whole: what is late belongs to it.
    pub today: bool,
    /// The beginnings of the words to look for.
    pub words: Vec<String>,
}

/// Words that only make the question.
const ASKING: &[&str] = &[
    "cosa", "che", "cos", "c", "è", "e", "ed", "il", "lo", "la", "i", "gli", "le", "l", "un",
    "una", "uno", "di", "del", "dello", "della", "dei", "degli", "delle", "dell", "d", "da", "dal",
    "dai", "dalla", "dall", "in", "nel", "nella", "nell", "a", "al", "alla", "ai", "all", "per",
    "con", "su", "sul", "mi", "ti", "si", "ci", "io", "noi", "ho", "hai", "ha", "abbiamo", "hanno",
    "devo", "deve", "dobbiamo", "devono", "fare", "fa", "fai", "faccio", "fanno", "sono", "siamo",
    "libero", "libera", "liberi", "qualcosa", "quando", "ora", "ore", "chi", "dove", "quale",
    "quali", "questo", "questa", "questi", "queste", "vedo", "vedi", "vediamo", "stato", "stata",
    "mio", "mia", "miei", "mie", "note", "nota", "tutto", "tutti", "what", "whats", "s", "do",
    "does", "have", "on", "the", "is", "are", "when", "my", "we", "to", "for", "at", "did", "me",
];

/// Reads `text`. `names` are the other members of the family.
#[must_use]
pub fn read(text: &str, names: &[String], now: OffsetDateTime) -> Question {
    let tk = tokens(&normalise(text));
    let mut used = vec![false; tk.len()];
    let has = |list: &[&str]| tk.iter().any(|t| list.contains(&t.w.as_str()));
    let is = |i: usize, list: &[&str]| tk.get(i).is_some_and(|t| list.contains(&t.w.as_str()));

    let bought = has(&["comprato", "comprata", "comprati", "comprate", "bought"]);
    let shopping = has(&["spesa", "shopping", "comprare", "buy"]);
    let done = has(&["fatto", "fatta", "fatte", "fatti", "done"])
        || (0..tk.len()).any(|i| {
            is(i, &["ho", "hai", "ha", "abbiamo", "hanno"])
                && tk.get(i + 1).is_some_and(|t| is_past(&t.w))
        });
    let what = if bought {
        What::Bought
    } else if shopping {
        What::ToBuy
    } else if done {
        What::Done
    } else if has(&["ritardo", "scaduto", "scaduti", "late", "overdue"]) {
        What::Late
    } else if (0..tk.len()).any(|i| is(i, &["senza"]) && is(i + 1, &["data"])) {
        What::Undated
    } else if has(&["impegni", "impegno", "appuntamenti", "appointments"]) {
        What::Appointments
    } else {
        What::Open
    };
    for (i, t) in tk.iter().enumerate() {
        used[i] |= matches!(
            t.w.as_str(),
            "comprato"
                | "comprata"
                | "comprati"
                | "comprate"
                | "bought"
                | "spesa"
                | "shopping"
                | "comprare"
                | "buy"
                | "lista"
                | "list"
                | "fatto"
                | "fatta"
                | "fatte"
                | "fatti"
                | "done"
                | "ritardo"
                | "scaduto"
                | "scaduti"
                | "late"
                | "overdue"
                | "impegni"
                | "impegno"
                | "appuntamenti"
                | "appointments"
                | "senza"
                | "data"
        );
    }

    let mut whose = if has(&["ho", "devo", "mi", "io", "mio", "mia", "miei", "mie", "sono", "i", "my"])
        // "i" is the English I, not the Italian article.
        && (has(&["ho", "devo", "mi", "io", "mio", "mia", "miei", "mie", "sono"]) || has(&["what", "do", "have"]))
    {
        Whose::Mine
    } else {
        Whose::Anyone
    };
    for (i, t) in tk.iter().enumerate() {
        if let Some(n) = names.iter().position(|n| n.to_lowercase() == t.w) {
            whose = Whose::Member(n);
            used[i] = true;
        }
    }

    let past = matches!(what, What::Done | What::Bought);
    let (range, whole_today) = match period(
        &tk.iter().map(|t| t.w.as_str()).collect::<Vec<_>>(),
        past,
        now,
        &mut used,
    ) {
        Some((from, to, all_day)) => (Some((from, to)), all_day && from.date() == now.date()),
        None => (None, false),
    };

    let words = tk
        .iter()
        .zip(&used)
        .filter(|(_, used)| !**used)
        .flat_map(|(t, _)| t.w.split(['\'', '’']))
        .filter(|w| !w.is_empty() && !ASKING.contains(w) && w.chars().all(char::is_alphanumeric))
        .map(stem)
        .collect();
    Question {
        what,
        whose,
        range,
        today: whole_today && what == What::Open,
        words,
    }
}

/// "chiamato", "venduto", "finito": what was done. "sabato" is a day.
fn is_past(w: &str) -> bool {
    w.len() > 5 && !is_weekday(w) && ["ato", "uto", "ito"].iter().any(|e| w.ends_with(e))
        || matches!(
            w,
            "preso" | "messo" | "scritto" | "chiuso" | "aperto" | "visto" | "letto" | "speso"
        )
}

/// The beginning a word shares with its other forms: "chiamato" and "chiamare", "tessera" and "tessere".
fn stem(w: &str) -> String {
    const VERB: [&str; 9] = [
        "are", "ere", "ire", "ato", "uto", "ito", "ata", "ando", "endo",
    ];
    let cut = VERB
        .iter()
        .find_map(|e| w.strip_suffix(e))
        .filter(|s| s.chars().count() >= 4)
        .or_else(|| {
            w.strip_suffix(['a', 'e', 'i', 'o'])
                .filter(|s| s.chars().count() >= 5)
        });
    cut.unwrap_or(w).to_owned()
}

/// The time a question is about: from, before, and whether it is a day as a whole. Marks the words it was read from.
fn period(
    w: &[&str],
    past: bool,
    now: OffsetDateTime,
    used: &mut [bool],
) -> Option<(PrimitiveDateTime, PrimitiveDateTime, bool)> {
    let today = now.date();
    let at = |i: usize| w.get(i).copied().unwrap_or("");
    let days = |from: Date, n: i64| {
        let start = |d: Date| PrimitiveDateTime::new(d, Time::MIDNIGHT);
        (start(from), start(from + Duration::days(n)))
    };
    // "prossima settimana", "settimana scorsa": how many away, and the words that say it.
    let away = |i: usize| {
        let mut near = [i.checked_sub(1), Some(i + 1)].into_iter().flatten();
        near.find_map(|j| match at(j) {
            "prossimo" | "prossima" | "next" => Some((1, j)),
            "scorso" | "scorsa" | "passato" | "passata" | "last" => Some((-1, j)),
            "questo" | "questa" | "this" => Some((0, j)),
            _ => None,
        })
    };
    for i in 0..w.len() {
        let monday = today - Duration::days(i64::from(today.weekday().number_days_from_monday()));
        let weekend = at(i) == "weekend" || at(i) == "fine" && at(i + 1) == "settimana";
        if weekend || matches!(at(i), "settimana" | "week") {
            let long = at(i) == "fine";
            let n = [away(i), long.then(|| away(i + 1)).flatten()]
                .into_iter()
                .flatten()
                .next();
            used[i] = true;
            if long {
                used[i + 1] = true;
            }
            if let Some((_, j)) = n {
                used[j] = true;
            }
            let from = monday + Duration::weeks(n.map_or(0, |n| n.0));
            let (from, to) = if weekend {
                days(from + Duration::days(5), 2)
            } else {
                days(from, 7)
            };
            return Some((from, to, false));
        }
        if matches!(at(i), "mese" | "month") {
            let n = away(i);
            used[i] = true;
            if let Some((_, j)) = n {
                used[j] = true;
            }
            let first = today.replace_day(1).ok()?;
            let (from, to) = match n.map_or(0, |n| n.0) {
                1 => (after_month(first)?, after_month(after_month(first)?)?),
                -1 => (month_start(first - Duration::days(1))?, first),
                _ => (first, after_month(first)?),
            };
            return Some((midnight(from), midnight(to), false));
        }
    }

    let hours_said = (0..w.len()).find_map(|i| {
        let hours = match at(i) {
            "mattina" | "stamattina" | "morning" => (0, 13),
            "pomeriggio" | "afternoon" => (12, 18),
            "sera" | "stasera" | "evening" | "tonight" => (18, 24),
            _ => return None,
        };
        used[i] = true;
        let this = matches!(at(i), "stamattina" | "stasera" | "tonight")
            || i.checked_sub(1)
                .is_some_and(|j| matches!(at(j), "questa" | "questo" | "this"));
        Some((hours, this))
    });
    let said = if let Some(i) = w.iter().position(|w| matches!(*w, "ieri" | "yesterday")) {
        used[i] = true;
        Some(today - Duration::days(1))
    } else if let Some((day, from, to)) = asked_day(&w.join(" "), now) {
        used[from..to.min(w.len())].fill(true);
        // What was done on Saturday was done last Saturday.
        let back = past && day > today && w[from..to.min(w.len())].iter().any(|w| is_weekday(w));
        Some(if back { day - Duration::days(7) } else { day })
    } else {
        hours_said.and_then(|(_, this)| this.then_some(today))
    };
    if let Some(day) = said {
        let (from, to) = days(day, 1);
        return Some(match hours_said {
            Some(((a, b), _)) => (from + Duration::hours(a), from + Duration::hours(b), false),
            None => (from, to, true),
        });
    }

    // A month by its name: this year's, or the nearest on the side the question looks at.
    let (i, month) = (0..w.len()).find_map(|i| month_of(at(i)).map(|m| (i, m)))?;
    used[i] = true;
    let year = match u8::from(month).cmp(&u8::from(today.month())) {
        std::cmp::Ordering::Less if !past => today.year() + 1,
        std::cmp::Ordering::Greater if past => today.year() - 1,
        _ => today.year(),
    };
    let from = Date::from_calendar_date(year, month, 1).ok()?;
    Some((midnight(from), midnight(after_month(from)?), false))
}

fn midnight(d: Date) -> PrimitiveDateTime {
    PrimitiveDateTime::new(d, Time::MIDNIGHT)
}

fn month_start(d: Date) -> Option<Date> {
    d.replace_day(1).ok()
}

/// The first day of the month after the one of `first`.
fn after_month(first: Date) -> Option<Date> {
    let year = first.year() + i32::from(first.month() == Month::December);
    Date::from_calendar_date(year, first.month().next(), 1).ok()
}
