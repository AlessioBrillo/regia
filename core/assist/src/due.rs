//! A due date proposed for a captured note: `norm-1`, then the reading of a message (`msg-1`) over the words of R0.
//!
//! The output is a proposal for a person to confirm, never a fact. These rules are the deterministic offline path
//! (report §6.1); no runtime is chosen here (ADR-008/009 stay proposed).

use std::num::NonZeroU16;

use regia_domain::RepeatUnit;
use time::{Date, OffsetDateTime, Time};

pub use crate::message::Chosen;
use crate::{
    message,
    normalise::{EN_UNITS, IT_UNITS, normalise},
    r0::is_weekday,
};

/// What the rules read in a note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Due {
    /// A day and a time.
    At {
        /// The proposed instant, at the offset of `now`.
        at: OffsetDateTime,
        /// Verbatim words of the normalised note the date came from.
        evidence: String,
        /// What the note left out and the rules chose.
        chosen: Option<Chosen>,
    },
    /// A day without a time: a person must choose the time.
    Day {
        /// The proposed day.
        day: Date,
        /// Verbatim words of the normalised note the date came from.
        evidence: String,
        /// What the note left out and the rules chose.
        chosen: Option<Chosen>,
    },
    /// The rules found a date they cannot resolve alone.
    Ask {
        /// Why: "am or pm", "two candidate days".
        reason: String,
        /// The day, when that much is clear.
        day: Option<Date>,
    },
    /// No date in the note.
    Nothing,
}

/// Why a note that repeats is not given a date: a single reminder would silently drop the repetition.
pub const RECURRING: &str = "recurring";

/// Versions of the steps, shown next to every proposal.
pub const PIPELINE: &str = "norm-1 + msg-1 + recur-2";

/// Proposes a due date for `text`, relative to `now` (whose offset is the person's local offset).
#[must_use]
pub fn propose_due(text: &str, now: OffsetDateTime) -> Due {
    let text = normalise(text);
    if recurs(&text) {
        return Due::Ask {
            reason: RECURRING.to_owned(),
            day: None,
        };
    }
    message::read(&text, now)
}

/// How a note repeats and when it first happens, for a person to confirm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repeats {
    /// How many units between two occurrences.
    pub every: NonZeroU16,
    /// The unit.
    pub unit: RepeatUnit,
    /// The words of the normalised note it was read from.
    pub evidence: String,
    /// The first time, as far as the note says it.
    pub first: Due,
}

/// Reads how a note repeats (`recur-2`): "ogni lunedì alle 9", "ogni 2 settimane". None when it does not, or when
/// a plain step cannot say it all ("ogni giorno tranne la domenica", "ogni lunedì e giovedì"): then [`propose_due`]
/// asks, and nothing is dropped in silence.
#[must_use]
pub fn propose_repeat(text: &str, now: OffsetDateTime) -> Option<Repeats> {
    /// Words that narrow a repetition or say another one next to it.
    const MORE: [&str; 21] = [
        "tranne",
        "eccetto",
        "salvo",
        "except",
        "feriale",
        "feriali",
        "festivo",
        "festivi",
        "lavorativo",
        "lavorativi",
        "weekdays",
        "weekend",
        "weekends",
        "alterni",
        "alterne",
        "fino",
        "until",
        "volte",
        "times",
        "twice",
        "ogni",
    ];
    let text = normalise(text);
    let words = bare(&text);
    let (at, len, every) = period(&words)?;
    let name = words[at + len - 1].as_str();
    // The first time is read by the same rules from the note without the repetition: "ogni lunedì alle 9" starts on
    // the "lunedì alle 9" they know, "ogni giorno alle 8" on "domani alle 8".
    let (unit, start) = match name {
        "giorno" | "giorni" => (RepeatUnit::Day, "domani"),
        "mattina" | "mattine" => (RepeatUnit::Day, "domani mattina"),
        "pomeriggio" => (RepeatUnit::Day, "domani pomeriggio"),
        "sera" | "sere" => (RepeatUnit::Day, "domani sera"),
        "day" | "days" => (RepeatUnit::Day, "tomorrow"),
        "morning" => (RepeatUnit::Day, "tomorrow morning"),
        "afternoon" => (RepeatUnit::Day, "tomorrow afternoon"),
        "evening" => (RepeatUnit::Day, "tomorrow evening"),
        "settimana" | "settimane" | "week" | "weeks" => (RepeatUnit::Week, ""),
        "mese" | "mesi" | "month" | "months" => (RepeatUnit::Month, ""),
        "anno" | "anni" | "year" | "years" => (RepeatUnit::Year, ""),
        day if is_weekday(day) => (RepeatUnit::Week, day),
        _ => return None,
    };
    let rest: Vec<&String> = words[..at].iter().chain(&words[at + len..]).collect();
    let more = |w: &String| MORE.contains(&w.as_str()) || is_span(w);
    let days = rest.iter().filter(|w| is_weekday(w)).count();
    let allowed = usize::from(matches!(unit, RepeatUnit::Week) && start.is_empty());
    if days > allowed || rest.into_iter().any(more) {
        return None;
    }
    let raw: Vec<&str> = text.split_whitespace().collect();
    let first = [&raw[..at], &[start], &raw[at + len..]].concat().join(" ");
    Some(Repeats {
        every,
        unit,
        evidence: raw[at..at + len]
            .join(" ")
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_owned(),
        // A series does not start on a day the rules made up ("ogni mese alle 9").
        first: match propose_due(&first, now) {
            Due::At {
                chosen: Some(_), ..
            }
            | Due::Day {
                chosen: Some(_), ..
            } => Due::Nothing,
            due => due,
        },
    })
}

/// Whether the note repeats, also in ways [`propose_repeat`] cannot say ("ogni primo lunedì", "ogni 5 del mese").
pub(crate) fn recurs(text: &str) -> bool {
    let words = bare(text);
    let w = |i: usize| words.get(i).map_or("", String::as_str);
    period(&words).is_some()
        || (0..words.len()).any(|i| {
            matches!(w(i), "ogni" | "every" | "each")
                && (matches!(
                    w(i + 1),
                    "primo"
                        | "secondo"
                        | "terzo"
                        | "ultimo"
                        | "first"
                        | "second"
                        | "third"
                        | "last"
                ) || step(w(i + 1)).is_some() && matches!(w(i + 2), "del" | "di" | "of"))
        })
}

/// Lower-case words without the punctuation around them, one per stretch between spaces.
fn bare(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .collect()
}

/// The first repetition in `words`: where it starts, how many words it takes and its step.
fn period(words: &[String]) -> Option<(usize, usize, NonZeroU16)> {
    let one = NonZeroU16::MIN;
    let w = |i: usize| words.get(i).map_or("", String::as_str);
    (0..words.len()).find_map(|i| {
        let (len, every) = match (w(i), w(i + 1)) {
            ("ogni" | "every" | "each", "other") => (3, NonZeroU16::new(2)?),
            ("ogni" | "every" | "each", n) => step(n).map_or((2, one), |n| (3, n)),
            ("tutti", "i") | ("tutte", "le") => (3, one),
            _ => return None,
        };
        is_period(w(i + len - 1)).then_some((i, len, every))
    })
}

/// "2" or "due"; a step of zero is none.
fn step(w: &str) -> Option<NonZeroU16> {
    let spelt = |units: &[&str]| units.iter().position(|u| *u == w);
    w.parse().ok().or_else(|| {
        let n = spelt(&IT_UNITS).or_else(|| spelt(&EN_UNITS))?;
        NonZeroU16::new(u16::try_from(n).ok()?)
    })
}

fn is_period(w: &str) -> bool {
    is_weekday(w)
        || is_span(w)
        || matches!(
            w,
            "mattina"
                | "mattine"
                | "pomeriggio"
                | "sera"
                | "sere"
                | "notte"
                | "morning"
                | "afternoon"
                | "evening"
                | "night"
        )
}

fn is_span(w: &str) -> bool {
    matches!(
        w,
        "giorno"
            | "giorni"
            | "settimana"
            | "settimane"
            | "mese"
            | "mesi"
            | "anno"
            | "anni"
            | "day"
            | "days"
            | "week"
            | "weeks"
            | "month"
            | "months"
            | "year"
            | "years"
    )
}

/// `HH:MM`, as R0 writes it and as a person types it.
#[must_use]
pub fn hh_mm(s: &str) -> Option<Time> {
    let (h, m) = s.trim().split_once(':')?;
    Time::from_hms(h.parse().ok()?, m.parse().ok()?, 0).ok()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use time::{Duration, Month, UtcOffset};

    use super::*;

    #[test]
    fn spoken_notes_get_a_day_and_a_time() {
        // A fixed instant, at +01:00 like a winter evening in Italy.
        let now = OffsetDateTime::from_unix_timestamp(1_765_350_000)
            .unwrap()
            .to_offset(UtcOffset::from_hms(1, 0, 0).unwrap());
        let tomorrow = now.date() + Duration::days(1);
        let at = |d: Date, h: u8| d.with_hms(h, 0, 0).unwrap().assume_offset(now.offset());
        match propose_due("Ricordami di chiamare il dentista domani alle dieci", now) {
            Due::At {
                at: got, evidence, ..
            } => {
                assert_eq!(got, at(tomorrow, 10));
                assert!(evidence.contains("domani"), "{evidence}");
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            propose_due("Remind me to call the dentist tomorrow at ten", now),
            Due::At { at: got, .. } if got == at(tomorrow, 10)
        ));
        assert!(matches!(
            propose_due("Tra due ore devo ritirare il pacco all'ufficio postale", now),
            Due::At { at: got, .. } if got == now + Duration::hours(2) - Duration::seconds(i64::from(now.second()))
        ));
        assert!(matches!(
            propose_due("Chiamare l'idraulico domani", now),
            Due::Day { day, .. } if day == tomorrow
        ));
        assert!(
            matches!(propose_due("domani alle tre", now), Due::Ask { day: Some(d), .. } if d == tomorrow)
        );
        assert_eq!(propose_due("Comprare latte pane e uova", now), Due::Nothing);
    }

    #[test]
    fn an_evening_hour_is_not_read_as_the_morning() {
        let now = OffsetDateTime::from_unix_timestamp(1_765_350_000)
            .unwrap()
            .to_offset(UtcOffset::from_hms(1, 0, 0).unwrap());
        for (text, ahead, time) in [
            ("Chiudere il gas domani sera alle 10", 1, (22, 0)),
            ("Domani alle 10 di sera chiudere il gas", 1, (22, 0)),
            ("Stasera alle 8:30 chiamare Anna", 0, (20, 30)),
            ("Stasera alle otto chiamare Anna", 0, (20, 0)),
            ("Domani pomeriggio alle 3, dentista", 1, (15, 0)),
            ("Domani alle tre del pomeriggio dentista", 1, (15, 0)),
            ("Call Anna tonight at 8", 0, (20, 0)),
            ("Call Anna tomorrow at 9pm", 1, (21, 0)),
            // Already unambiguous, or not an evening.
            ("Domani sera alle 21 chiamare Anna", 1, (21, 0)),
            ("Domani mattina alle 10 dentista", 1, (10, 0)),
            ("Domani alle 10 preparare la sera", 1, (10, 0)),
        ] {
            let Due::At { at, .. } = propose_due(text, now) else {
                panic!("{text}: {:?}", propose_due(text, now))
            };
            assert_eq!(at.date(), now.date() + Duration::days(ahead), "{text}");
            assert_eq!((at.hour(), at.minute()), time, "{text}");
        }
    }

    #[test]
    fn a_recurring_phrase_asks_instead_of_becoming_one_date() {
        let now = OffsetDateTime::from_unix_timestamp(1_765_350_000)
            .unwrap()
            .to_offset(UtcOffset::from_hms(1, 0, 0).unwrap());
        let recurring = Due::Ask {
            reason: RECURRING.to_owned(),
            day: None,
        };
        for text in [
            "Portare fuori la carta ogni lunedì",
            "Ogni lunedì alle 9 portare fuori la carta",
            "Pagare l'affitto ogni mese",
            "Annaffiare le piante ogni 2 giorni",
            "Annaffiare le piante tutti i giorni alle 8",
            "Take the bins out every monday at 9",
        ] {
            assert_eq!(propose_due(text, now), recurring, "{text}");
        }
        for text in [
            "Riunione ogni primo lunedì",
            "Pagare l'affitto ogni 5 del mese",
        ] {
            assert_eq!(propose_due(text, now), recurring);
            assert_eq!(propose_repeat(text, now), None, "{text}");
        }
        // "ogni" without a period is just a word.
        assert!(matches!(
            propose_due("Lavare ogni cosa domani alle 9", now),
            Due::At { .. }
        ));
    }

    #[test]
    fn a_repetition_is_read_with_its_step_and_first_time() {
        // Wednesday 10 December 2025, 08:00 at +01:00.
        let now = OffsetDateTime::from_unix_timestamp(1_765_350_000)
            .unwrap()
            .to_offset(UtcOffset::from_hms(1, 0, 0).unwrap());
        let day = |n: u8| Date::from_calendar_date(2025, Month::December, n).unwrap();
        let read = |text: &str| {
            let r = propose_repeat(text, now).unwrap_or_else(|| panic!("{text}"));
            let first = match r.first {
                Due::At { at, .. } => Some((at.date(), Some(at.hour()))),
                Due::Day { day, .. } => Some((day, None)),
                _ => None,
            };
            (r.every.get(), r.unit, r.evidence, first)
        };
        let got = |every, unit, words: &str, first| (every, unit, words.to_owned(), first);
        for (text, expected) in [
            (
                "Portare fuori la carta ogni lunedì alle 9",
                got(1, RepeatUnit::Week, "ogni lunedì", Some((day(15), Some(9)))),
            ),
            (
                "Ogni lunedì, portare fuori la carta",
                got(1, RepeatUnit::Week, "Ogni lunedì", Some((day(15), None))),
            ),
            (
                "Annaffiare le piante ogni due giorni alle otto",
                got(
                    2,
                    RepeatUnit::Day,
                    "ogni due giorni",
                    Some((day(11), Some(8))),
                ),
            ),
            (
                "Annaffiare le piante tutti i giorni alle 8",
                got(
                    1,
                    RepeatUnit::Day,
                    "tutti i giorni",
                    Some((day(11), Some(8))),
                ),
            ),
            (
                "Chiudere il gas ogni sera alle 10",
                got(1, RepeatUnit::Day, "ogni sera", Some((day(11), Some(22)))),
            ),
            (
                "Ogni settimana il martedì alle 9 pulire il filtro",
                got(
                    1,
                    RepeatUnit::Week,
                    "Ogni settimana",
                    Some((day(16), Some(9))),
                ),
            ),
            (
                "Pagare l'affitto ogni mese",
                got(1, RepeatUnit::Month, "ogni mese", None),
            ),
            (
                "Water the plants every other day at 9",
                got(
                    2,
                    RepeatUnit::Day,
                    "every other day",
                    Some((day(11), Some(9))),
                ),
            ),
        ] {
            assert_eq!(read(text), expected, "{text}");
        }
    }

    #[test]
    fn a_repetition_a_step_cannot_say_is_asked_not_guessed() {
        let now = OffsetDateTime::from_unix_timestamp(1_765_350_000).unwrap();
        for text in [
            "Portare fuori il cane ogni giorno tranne la domenica",
            "Palestra ogni lunedì e giovedì alle 18",
            "Prendere il pane ogni giorno feriale alle 8",
            "Annaffiare 2 volte ogni settimana",
            "Annaffiare ogni 0 giorni",
        ] {
            assert_eq!(propose_repeat(text, now), None, "{text}");
        }
        assert_eq!(propose_repeat("Dentista lunedì alle 9", now), None);
    }
}
