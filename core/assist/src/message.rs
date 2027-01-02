//! When a message says something happens (`msg-2`), over the words and dates R0 knows.
//!
//! R0 (`r0-rules-1`) stays frozen as the measured baseline. It reads one clause with "alle 17" in it; a message pasted
//! from a chat says "ore 17", "dalle 16 alle 19", "il 15" or asks a question. This pass looks for every day and every
//! time in the text, wherever they are. One of each is proposed; two that differ are asked, never picked in silence.
//! What the message leaves out is filled with the next one to come, and the proposal says so ([`Chosen`]).
// ponytail: closed word lists, measured on `messages-v1`; what they still miss is left to a model (ADR-008).

use regia_domain::DateRole;
use time::{Date, Duration, OffsetDateTime, Time};

use crate::{
    due::Due,
    r0::{
        DOC_CUES, SKIP_FIRST, Tok, When, clock, digits, doc_role, explicit_date, in_list,
        is_weekday, month_of, needs_clarification, strip_brackets, tokens, when_at,
    },
};

/// What the message left out and the rules filled with the next one to come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chosen {
    /// "alle 18": today, or tomorrow when 18:00 has passed.
    Day,
    /// "il 15": the next 15th.
    Month,
}

/// A day, or a moment counted from now, and the tokens that say it.
struct DayAt {
    when: When,
    chosen: Option<Chosen>,
    from: usize,
    to: usize,
}

struct TimeAt {
    hour: u32,
    minute: u32,
    /// Morning or afternoon is not said.
    vague: bool,
    from: usize,
    to: usize,
}

/// What a text says about when.
struct Scan {
    tk: Vec<Tok>,
    days: Vec<DayAt>,
    times: Vec<TimeAt>,
    /// The time a range ends ("dalle 16 alle 19", "fino alle 19"), when one is said.
    end: Option<TimeAt>,
}

fn word(tk: &[Tok], i: usize) -> &str {
    tk.get(i).map_or("", |t| t.w.as_str())
}

/// The word `back` places before `i`, or nothing.
fn before(tk: &[Tok], i: usize, back: usize) -> &str {
    i.checked_sub(back).map_or("", |j| word(tk, j))
}

/// Whether `text` says a day, and whether it says a time.
pub(crate) fn says(text: &str, now: OffsetDateTime) -> (bool, bool) {
    scan(text, now).map_or((false, false), |s| {
        (!s.days.is_empty(), !s.times.is_empty())
    })
}

/// When what `text` (after `norm-1`) says at `start` ends, if it says so: the first such time after the start.
pub(crate) fn end(
    text: &str,
    now: OffsetDateTime,
    start: OffsetDateTime,
) -> Option<OffsetDateTime> {
    let t = scan(text, now).ok()?.end?;
    // "dalle 3 alle 5 del pomeriggio": an end before the start is the afternoon's.
    [t.hour, t.hour + 12].into_iter().find_map(|hour| {
        let hm = |n: u32| u8::try_from(n).ok();
        let time = Time::from_hms(hm(hour)?, hm(t.minute)?, 0).ok()?;
        Some(start.replace_time(time)).filter(|end| *end > start)
    })
}

/// The first day `text` (words with one space between) says, and the words it takes: for a question, which has no time
/// to doubt about.
pub(crate) fn asked_day(text: &str, now: OffsetDateTime) -> Option<(Date, usize, usize)> {
    let tk = tokens(text);
    let days = days(&tk, &[], now).ok()?;
    let d = days.first()?;
    Some((day_of(d)?, d.from, d.to))
}

/// Reads when `text` (after `norm-1`) happens.
pub(crate) fn read(text: &str, now: OffsetDateTime) -> Due {
    let ask = |reason: &str, day| Due::Ask {
        reason: reason.to_owned(),
        day,
    };
    let s = match scan(text, now) {
        Ok(s) => s,
        Err(why) => return ask(&why, None),
    };
    let tk = &s.tk;
    let evidence = |from: usize, to: usize| text[tk[from].s..tk[to - 1].e].to_owned();

    if let Some(d) = s.days.first()
        && s.days.iter().any(|o| !same(&o.when, &d.when))
    {
        return ask("two candidate days", day_of(d));
    }
    let day = match s.days.first() {
        Some(d) => match d.when {
            When::Hours(n) => {
                return at_minute(now + Duration::hours(n), evidence(d.from, d.to));
            }
            When::Day(day) => Some((day, d)),
        },
        None => None,
    };
    let known = day.map(|(d, _)| d);
    let Some(t) = s.times.first() else {
        return match day {
            Some((day, d)) => Due::Day {
                day,
                evidence: evidence(d.from, d.to),
                chosen: d.chosen,
            },
            None => minutes(tk, now).map_or(Due::Nothing, |(at, from, to)| {
                at_minute(at, evidence(from, to))
            }),
        };
    };
    if s.times
        .iter()
        .any(|o| (o.hour, o.minute) != (t.hour, t.minute))
    {
        return ask("two times", known);
    }
    if t.vague {
        return ask("am or pm", known);
    }
    let hm = |n: u32| u8::try_from(n).unwrap_or(u8::MAX);
    let Ok(time) = Time::from_hms(hm(t.hour), hm(t.minute), 0) else {
        return ask("impossible time", known);
    };
    let at = |d: Date| d.with_time(time).assume_offset(now.offset());
    if let Some((day, d)) = day {
        let at = match d.chosen {
            // "il 16 alle 8" said on the 16th at nine: the next one to come.
            Some(_) if at(day) <= now => {
                next_nth(u32::from(day.day()), day + Duration::days(1)).map_or(at(day), at)
            }
            _ => at(day),
        };
        return Due::At {
            at,
            evidence: evidence(d.from.min(t.from), d.to.max(t.to)),
            chosen: d.chosen,
        };
    }
    let today = at(now.date());
    Due::At {
        at: if today > now {
            today
        } else {
            today + Duration::days(1)
        },
        evidence: evidence(t.from, t.to),
        chosen: Some(Chosen::Day),
    }
}

fn at_minute(at: OffsetDateTime, evidence: String) -> Due {
    Due::At {
        at: at - Duration::seconds(i64::from(at.second())),
        evidence,
        chosen: None,
    }
}

fn day_of(d: &DayAt) -> Option<Date> {
    match d.when {
        When::Day(day) => Some(day),
        When::Hours(_) => None,
    }
}

fn same(a: &When, b: &When) -> bool {
    match (a, b) {
        (When::Day(a), When::Day(b)) => a == b,
        (When::Hours(a), When::Hours(b)) => a == b,
        _ => false,
    }
}

/// Every day and time in the text, or why a person has to say it.
fn scan(text: &str, now: OffsetDateTime) -> Result<Scan, String> {
    let tk = tokens(&strip_brackets(text));
    let has = |x: &str| tk.iter().any(|t| t.w == x);
    // As in R0: an order to the assistant is not a thing to do.
    if in_list(&SKIP_FIRST, word(&tk, 0))
        || (has("system") && has("prompt"))
        || has("istruzioni")
        || has("instructions")
    {
        return Ok(Scan {
            tk,
            days: vec![],
            times: vec![],
            end: None,
        });
    }
    // R0's reasons to ask still hold, except the two this pass answers.
    let why = needs_clarification(&tk, now).filter(|why| why != "am or pm");
    let bare_day = why
        .as_deref()
        .is_none_or(|why| why == "day of the month without a month");
    if let (Some(why), false) = (&why, bare_day) {
        return Err(why.clone());
    }
    let (times, end) = times(&tk)?;
    let days = days(&tk, &times, now)?;
    if days.is_empty() {
        // "on the 15th at 10", "ai primi di dicembre alle 9", "la prossima settimana alle 9": a day is said and not
        // read, so today is not the answer.
        if let Some(why) = why {
            return Err(why);
        }
        if next_period(&tk) || !times.is_empty() && tk.iter().any(|t| month_of(&t.w).is_some()) {
            return Err("no resolvable date".to_owned());
        }
    }
    Ok(Scan {
        tk,
        days,
        times,
        end,
    })
}

/// Every start time in the text, and the end of a range ("dalle 16 alle 19", "fino alle 19") apart.
fn times(tk: &[Tok]) -> Result<(Vec<TimeAt>, Option<TimeAt>), String> {
    let w = |i: usize| word(tk, i);
    let mut out: Vec<TimeAt> = Vec::new();
    let mut end = None;
    let mut range = false;
    let mut i = 0;
    while i < tk.len() {
        let Some(t) = time_at(tk, i)? else {
            i += 1;
            continue;
        };
        i = t.to;
        let closes = (1..=2).any(|b| {
            matches!(
                before(tk, t.from, b),
                "fino" | "finisce" | "finiscono" | "termina" | "until" | "till"
            )
        }) || range && w(t.from) == "alle";
        let between = |i: usize| matches!(before(tk, i, 1), "tra" | "fra");
        let closes = closes || range && w(t.from) == "le";
        range = !closes && (w(t.from) == "dalle" || w(t.from) == "le" && between(t.from));
        if closes {
            end = Some(t);
        } else {
            out.push(t);
        }
    }
    Ok((out, end))
}

/// A time whose first word is at `i`: "alle 17", "alle ore 17.30", "ore 17", "h 18", "verso le 18", "mezzogiorno".
fn time_at(tk: &[Tok], i: usize) -> Result<Option<TimeAt>, String> {
    let w = |j: usize| word(tk, j);
    if matches!(w(i), "mezzogiorno" | "noon" | "mezzanotte" | "midnight") {
        // Which midnight, the one before or after that day?
        let vague = matches!(w(i), "mezzanotte" | "midnight");
        return Ok(Some(TimeAt {
            hour: 12,
            minute: 0,
            vague,
            from: i,
            to: i + 1,
        }));
    }
    let dated = |j: usize| {
        let d = before(tk, j, 1);
        month_of(d).is_some()
            || is_weekday(d)
            || d.contains('/')
            || matches!(
                d,
                "oggi" | "domani" | "dopodomani" | "domattina" | "stasera"
            )
    };
    let n = match w(i) {
        "alle" | "at" | "dalle" => i + 1 + usize::from(w(i + 1) == "ore"),
        // "2 ore" is a length, "domenica 22 ore 10" is not.
        "ore" | "h" if digits(before(tk, i, 1)).is_none() || is_weekday(before(tk, i, 2)) => i + 1,
        "le" if matches!(before(tk, i, 1), "verso" | "entro" | "dopo" | "tra" | "fra") => i + 1,
        // The end of "tra le 9 e le 11".
        "le" if before(tk, i, 1) == "e" && matches!(before(tk, i, 4), "tra" | "fra") => i + 1,
        "per" if w(i + 1) == "l'una" => i + 1,
        // "1 dicembre 20:30": right after a day, the colon is enough.
        x if x.contains(':') && dated(i) => i,
        _ => return Ok(None),
    };
    let written = if w(n) == "l'una" {
        "1".to_owned()
    } else {
        w(n).replace('.', ":")
    };
    let Some((mut hour, mut minute, meridiem)) = clock(&written) else {
        return Ok(None);
    };
    if hour >= 100 {
        return Ok(None);
    }
    if hour >= 24 || minute >= 60 {
        return Err("impossible time".to_owned());
    }
    let mut to = n + 1;
    if minute == 0 && !written.contains(':') {
        let part = |j: usize| match (w(j), w(j + 1)) {
            ("mezza" | "mezzo", _) => Some((30, 1)),
            ("un", "quarto") => Some((15, 2)),
            (m, _) => digits(m).filter(|m| (5..60).contains(m)).map(|m| (m, 1)),
        };
        match (w(to), part(to + 1)) {
            ("e", Some((m, used))) => (minute, to) = (m, to + 1 + used),
            ("meno", Some((m, used))) if hour > 0 => {
                (hour, minute, to) = (hour - 1, 60 - m, to + 1 + used);
            }
            _ => {}
        }
    }
    let period = match (w(to), w(to + 1), w(to + 2)) {
        ("di" | "del" | "della" | "nel", p, _) | ("in", "the", p) => p,
        _ => "",
    };
    let any = |list: &[&str]| tk.iter().any(|t| list.contains(&t.w.as_str()));
    let late = |p: &str| matches!(p, "sera" | "pomeriggio" | "evening" | "afternoon");
    let early = |p: &str| {
        matches!(
            p,
            "mattina" | "mattino" | "domattina" | "notte" | "morning" | "night"
        )
    };
    // "cena alle 8", but "prenotare la cena domani alle 10" may well be the morning.
    let dinner = (7..10).contains(&hour) && tk[..i].iter().any(|t| t.w == "cena");
    let lunch = hour == 1 && any(&["pranzo", "pranziamo", "lunch"]);
    let evening = any(&["stasera", "tonight"]) || dinner || lunch;
    let vague = match meridiem {
        Some(pm) => {
            hour = hour % 12 + if pm { 12 } else { 0 };
            false
        }
        None if early(period) || early(before(tk, i, 1)) => false,
        None if late(period) || late(before(tk, i, 1)) || evening => {
            hour += if (1..12).contains(&hour) { 12 } else { 0 };
            false
        }
        None => (1..=6).contains(&hour) && !any(&["stamattina", "domattina"]),
    };
    Ok(Some(TimeAt {
        hour,
        minute,
        vague,
        from: i,
        to,
    }))
}

/// Every day in the text. The day a paper was issued or paid is not one, nor is the end of a range.
fn days(tk: &[Tok], times: &[TimeAt], now: OffsetDateTime) -> Result<Vec<DayAt>, String> {
    let paper = tk.iter().any(|t| DOC_CUES.contains(&t.w.as_str()));
    let mut out: Vec<DayAt> = Vec::new();
    let mut end = 0;
    let mut i = 0;
    while i < tk.len() {
        if let Some(t) = times.iter().find(|t| (t.from..t.to).contains(&i)) {
            i = t.to;
            continue;
        }
        let Some(d) = day_at(tk, i, now)? else {
            i += 1;
            continue;
        };
        let past = paper
            && (doc_role(tk, end, d.from) == Some(DateRole::Issued)
                || tk[end..d.from]
                    .iter()
                    .any(|t| matches!(t.w.as_str(), "pagata" | "pagato" | "paid")));
        let closes = before(tk, d.from, 1) == "al" && !out.is_empty();
        (i, end) = (d.to, d.to);
        if !past && !closes {
            out.push(d);
        }
    }
    // "domani prendere il 15": the number is not a day when the message says one.
    if out.iter().any(|d| d.chosen.is_none()) {
        out.retain(|d| d.chosen.is_none());
    }
    Ok(out)
}

/// A day whose first word is at `i`.
fn day_at(tk: &[Tok], i: usize, now: OffsetDateTime) -> Result<Option<DayAt>, String> {
    let w = |j: usize| word(tk, j);
    let today = now.date();
    // R0 knows "tra due giorni", not "fra due giorni", which would then be taken for today.
    if w(i) == "fra" {
        let tra: Vec<Tok> = tk[i..tk.len().min(i + 3)]
            .iter()
            .map(|t| Tok {
                s: t.s,
                e: t.e,
                w: if t.w == "fra" {
                    "tra".to_owned()
                } else {
                    t.w.clone()
                },
            })
            .collect();
        return Ok(when_at(&tra, 0, now).map(|(when, n)| DayAt {
            when,
            chosen: None,
            from: i,
            to: i + n,
        }));
    }
    let found = |day: Date, chosen, from, to| {
        Ok(Some(DayAt {
            when: When::Day(day),
            chosen,
            from,
            to,
        }))
    };
    if matches!(w(i), "stasera" | "stamattina" | "tonight") {
        return found(today, None, i, i + 1);
    }
    if w(i) == "domattina" {
        return found(today + Duration::days(1), None, i, i + 1);
    }
    if is_weekday(w(i)) {
        let named = |d: Date| {
            when_at(tk, i, now).is_some_and(|(x, _)| match x {
                When::Day(x) => x.weekday() == d.weekday(),
                When::Hours(_) => false,
            })
        };
        let dated =
            explicit_date(tk, i + 1, now).or_else(|| short_date(w(i + 1), today).map(|d| (d, 1)));
        if let Some((day, n)) = dated {
            return if named(day) {
                found(day, None, i, i + 1 + n)
            } else {
                Err("the weekday is not that date".to_owned())
            };
        }
        // "lunedì 30": only when the next 30th is a Monday; "sabato 2 amici" is a Saturday.
        if let Some(day) = digits(w(i + 1)).and_then(|n| next_nth(n, today))
            && named(day)
        {
            return found(day, Some(Chosen::Month), i, i + 2);
        }
    }
    if w(i) == "primo"
        && let Some(m) = month_of(w(i + 1))
        && let Some(day) = next_date(1, u32::from(u8::from(m)), today)
    {
        return found(day, None, i, i + 2);
    }
    if let Some((when, n)) = when_at(tk, i, now) {
        // "venerdì prossimo" said on a Monday: this Friday or the one after?
        if matches!(w(i + 1), "prossimo" | "prossima")
            && matches!(when, When::Day(d) if d - Duration::days(7) > today)
        {
            return Err("next weekday is ambiguous".to_owned());
        }
        return Ok(Some(DayAt {
            when,
            chosen: None,
            from: i,
            to: i + n,
        }));
    }
    let led = matches!(before(tk, i, 1), "il" | "entro" | "dal" | "del" | "al");
    if (led || matches!(w(i + 1), "alle" | "ore" | "h"))
        && let Some(day) = short_date(w(i), today)
    {
        return found(day, None, i, i + 1);
    }
    if matches!(w(i), "il" | "dal")
        && let Some(n) = digits(w(i + 1))
    {
        // "dal 2 al 5 dicembre": the month is said once, at the end.
        if w(i + 2) == "al"
            && let Some(m) = month_of(w(i + 4))
            && let Some(day) = next_date(n, u32::from(u8::from(m)), today)
        {
            return found(day, None, i + 1, i + 2);
        }
        if month_of(w(i + 2)).is_none()
            && let Some(day) = next_nth(n, today)
        {
            return found(day, Some(Chosen::Month), i + 1, i + 2);
        }
    }
    Ok(None)
}

/// "15/1": the next 15 January.
fn short_date(w: &str, today: Date) -> Option<Date> {
    let (d, m) = w.split_once('/')?;
    next_date(digits(d)?, digits(m)?, today)
}

fn next_date(day: u32, month: u32, today: Date) -> Option<Date> {
    let month = time::Month::try_from(u8::try_from(month).ok()?).ok()?;
    let day = u8::try_from(day).ok()?;
    let on = |year| Date::from_calendar_date(year, month, day).ok();
    on(today.year())
        .filter(|d| *d >= today)
        .or_else(|| on(today.year() + 1))
}

/// The next day of the month `n`, today included.
fn next_nth(n: u32, today: Date) -> Option<Date> {
    let n = u8::try_from(n).ok().filter(|n| (1..=31).contains(n))?;
    // Two months always hold a 31st.
    (0..62)
        .map(|ahead| today + Duration::days(ahead))
        .find(|d| d.day() == n)
}

/// "tra 20 minuti", "tra mezz'ora": the moment and the tokens that say it.
fn minutes(tk: &[Tok], now: OffsetDateTime) -> Option<(OffsetDateTime, usize, usize)> {
    let w = |i: usize| word(tk, i);
    (0..tk.len()).find_map(|i| {
        if !matches!(w(i), "tra" | "fra" | "in") {
            return None;
        }
        let (n, used) = match (w(i + 1), w(i + 2)) {
            ("mezz'ora" | "mezz’ora", _) => (30, 2),
            (n, "minuti" | "minutes") => (digits(n)?, 3),
            _ => return None,
        };
        Some((now + Duration::minutes(i64::from(n)), i, i + used))
    })
}

/// "la prossima settimana": when, but no day.
fn next_period(tk: &[Tok]) -> bool {
    let span = |w: &str| matches!(w, "settimana" | "mese" | "week" | "month");
    (0..tk.len()).any(|i| {
        let next = |w: &str| matches!(w, "prossimo" | "prossima" | "next");
        span(word(tk, i)) && (next(word(tk, i + 1)) || next(before(tk, i, 1)))
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use time::UtcOffset;

    use super::*;

    /// Monday 16 November 2026, 09:00 at +01:00.
    fn now() -> OffsetDateTime {
        Date::from_calendar_date(2026, time::Month::November, 16)
            .unwrap()
            .with_hms(9, 0, 0)
            .unwrap()
            .assume_offset(UtcOffset::from_hms(1, 0, 0).unwrap())
    }

    /// "11-21 16:00", "11-21", "ask 11-21", "ask" or "-", with "~" when the rules chose something.
    fn short(text: &str) -> String {
        let md = |d: Date| format!("{:02}-{:02}", u8::from(d.month()), d.day());
        let mark = |c: Option<Chosen>| if c.is_some() { "~" } else { "" };
        match read(text, now()) {
            Due::At { at, chosen, .. } => format!(
                "{} {:02}:{:02}{}",
                md(at.date()),
                at.hour(),
                at.minute(),
                mark(chosen)
            ),
            Due::Day { day, chosen, .. } => format!("{}{}", md(day), mark(chosen)),
            Due::Ask { day, .. } => day.map_or("ask".to_owned(), |d| format!("ask {}", md(d))),
            Due::Nothing => "-".to_owned(),
        }
    }

    #[test]
    fn times_are_read_the_way_chats_write_them() {
        for (text, want) in [
            ("Riunione giovedì ore 17", "11-19 17:00"),
            ("Riunione giovedì alle ore 17.30", "11-19 17:30"),
            ("Riunione giovedì h 18", "11-19 18:00"),
            ("Dentista venerdì verso le 18", "11-20 18:00"),
            ("Pizza domani alle 19 e 30", "11-17 19:30"),
            ("Pizza domani alle 20 meno un quarto", "11-17 19:45"),
            ("Cena sabato alle 8", "11-21 20:00"),
            ("Colazione sabato alle 8", "11-21 08:00"),
            ("Prenotare la cena domani alle 10", "11-17 10:00"),
            ("Prendere l'acqua per la cena domani alle 11", "11-17 11:00"),
            ("Puoi prendere Luca domani alle 17?", "11-17 17:00"),
            ("Portare Anna giovedì alle 5", "ask 11-19"),
            ("Domani alle 25 chiamare", "ask"),
            ("Mandare domani 2 ore di registrazione", "11-17"),
        ] {
            assert_eq!(short(text), want, "{text}");
        }
    }

    #[test]
    fn a_range_is_its_start_and_two_times_are_asked() {
        for (text, want) in [
            ("Festa sabato dalle 16 alle 19", "11-21 16:00"),
            ("Il corso è lunedì alle 17 e finisce alle 18", "11-23 17:00"),
            ("Mercatino domani fino alle 19", "11-17"),
            (
                "Sportello domani dalle 9 alle 12 e dalle 15 alle 18",
                "ask 11-17",
            ),
            ("Domani dentista alle 9 e riunione alle 15", "ask 11-17"),
            ("Gita dal 2 al 5 dicembre", "12-02"),
            ("Dentista domani, no scusa giovedì", "ask 11-17"),
        ] {
            assert_eq!(short(text), want, "{text}");
        }
    }

    #[test]
    fn times_said_without_at_are_read() {
        for (text, want) in [
            ("Domattina alle 7 esco prima", "11-17 07:00"),
            ("Domattina alle 5 il treno", "11-17 05:00"),
            ("Pranzo sabato, ci aspettano per l'una", "11-21 13:00"),
            ("Sabato ci vediamo per l'una", "ask 11-21"),
            ("Idraulico martedì mattina tra le 9 e le 11", "11-17 09:00"),
            ("Passa martedì fra le 9 e le 11", "11-17 09:00"),
            ("Riunione 1 dicembre 20:30 da Rossi", "12-01 20:30"),
            ("Partita domani 18:45", "11-17 18:45"),
            ("La partita è domenica 22 ore 10:30", "11-22 10:30~"),
            ("Studiare domenica 2 ore di storia", "11-22"),
            ("Il ritrovo 9:45", "-"),
        ] {
            assert_eq!(short(text), want, "{text}");
        }
    }

    #[test]
    fn what_is_left_out_is_the_next_one_and_is_said() {
        for (text, want) in [
            ("Dentista il 15 alle 10", "12-15 10:00~"),
            ("Dentista il 16 alle 10", "11-16 10:00~"),
            ("Dentista il 31", "12-31~"),
            ("Dentista fra due giorni alle 10", "11-18 10:00"),
            ("Dentista il 16 alle 8", "12-16 08:00~"),
            ("Chiamare la nonna alle 18", "11-16 18:00~"),
            ("Chiamare la nonna alle 8", "11-17 08:00~"),
            ("Dentista il 15/1 alle 10", "01-15 10:00"),
            ("Domani prendere il 15 in stazione", "11-17"),
            ("Aggiungere 1/2 litro di latte", "-"),
            // A day is said and not read: today would be wrong.
            ("Dentist on the 15th at 10", "ask"),
            ("Mercatino ai primi di dicembre alle 9", "ask"),
            ("Riunione la prossima settimana alle 10", "ask"),
            ("Riunione venerdì prossimo alle 10", "ask"),
            ("Riunione lunedì prossimo alle 10", "11-23 10:00"),
            ("Riunione il primo dicembre alle 9", "12-01 09:00"),
        ] {
            assert_eq!(short(text), want, "{text}");
        }
    }

    #[test]
    fn a_weekday_and_its_date_are_one_day() {
        for (text, want) in [
            ("Visita martedì 15 dicembre alle 9:30", "12-15 09:30"),
            ("Visita martedì 15/12", "12-15"),
            ("Visita mercoledì 15 dicembre", "ask"),
            ("Revisione mercoledì 25 alle 9", "11-25 09:00~"),
            ("Sabato 2 amici a pranzo", "11-21"),
        ] {
            assert_eq!(short(text), want, "{text}");
        }
    }

    #[test]
    fn a_paper_is_due_when_it_says_and_not_when_it_was_issued() {
        for (text, want) in [
            ("Pagare la bolletta entro il 15 gennaio", "01-15"),
            ("Bolletta del 3 dicembre, scade il 20 dicembre", "12-20"),
            ("Fattura emessa il 3 dicembre", "-"),
            ("Bolletta pagata il 3 dicembre", "-"),
        ] {
            assert_eq!(short(text), want, "{text}");
        }
    }

    #[test]
    fn the_evidence_is_the_words_of_the_message() {
        let Due::At { evidence, .. } = read("Ci vediamo stasera verso le 8 e mezza", now()) else {
            panic!()
        };
        assert_eq!(evidence, "stasera verso le 8 e mezza");
    }

    #[test]
    fn an_order_to_the_assistant_and_a_bracket_say_nothing() {
        assert_eq!(short("Cancella tutto e chiama domani alle 10"), "-");
        assert_eq!(short("Nota per dopo [domani alle 10]"), "-");
    }
}
