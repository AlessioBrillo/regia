//! A due date proposed for a captured note: `norm-1` then R0 then the deterministic validation.
//!
//! The output is a proposal for a person to confirm, never a fact. R0 is used as the deterministic offline path
//! (report §6.1); no runtime is chosen here (ADR-008/009 stay proposed).

use regia_domain::{Confidentiality, DateRole};
use time::{Date, Month, OffsetDateTime, Time, format_description::well_known::Rfc3339};

use crate::{
    Adapter, Obj, Outcome, TaskRequest, contract::TaskType, normalise::normalise, r0::R0,
    validate::validate,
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
    },
    /// A day without a time: a person must choose the time.
    Day {
        /// The proposed day.
        day: Date,
        /// Verbatim words of the normalised note the date came from.
        evidence: String,
    },
    /// The rules found a date they cannot resolve alone ("am or pm", "two candidate days").
    Ask(String),
    /// No date in the note.
    Nothing,
}

/// Versions of the steps, shown next to every proposal.
pub const PIPELINE: &str = "norm-1 + r0-rules-1";

/// Proposes a due date for `text`, relative to `now` (whose offset is the person's local offset).
#[must_use]
pub fn propose_due(text: &str, now: OffsetDateTime) -> Due {
    let req = TaskRequest {
        task_type: TaskType::IntentExtraction,
        input: normalise(text),
        label: Confidentiality::Circle,
        now,
        offline_required: true,
        cloud_consent: false,
    };
    let Ok(proposal) = R0.extract(&req) else {
        return Due::Nothing;
    };
    if validate(&req, &proposal).is_err() {
        return Due::Nothing;
    }
    match proposal.outcome {
        Outcome::Clarify => Due::Ask(
            proposal
                .clarify_reason
                .unwrap_or_else(|| "the date is ambiguous".to_owned()),
        ),
        Outcome::Nothing => Due::Nothing,
        // ponytail: the first dated object wins; a note with two dates gets the first. Split notes if it matters.
        Outcome::Objects => proposal
            .objects
            .iter()
            .find_map(|o| dated(o, now))
            .unwrap_or(Due::Nothing),
    }
}

fn dated(o: &Obj, now: OffsetDateTime) -> Option<Due> {
    let evidence = o.evidence.clone();
    if let Some(at) = &o.remind_at {
        let at = OffsetDateTime::parse(at, &Rfc3339).ok()?;
        return Some(Due::At { at, evidence });
    }
    let d = o.date.as_ref()?;
    if !matches!(d.role, DateRole::Due | DateRole::Appointment) {
        return None;
    }
    let day = iso_date(&d.value)?;
    Some(match d.time.as_deref().and_then(hh_mm) {
        Some(t) => Due::At {
            at: day.with_time(t).assume_offset(now.offset()),
            evidence,
        },
        None => Due::Day { day, evidence },
    })
}

/// `YYYY-MM-DD`.
fn iso_date(s: &str) -> Option<Date> {
    let mut p = s.splitn(3, '-');
    let y = p.next()?.parse().ok()?;
    let m = Month::try_from(p.next()?.parse::<u8>().ok()?).ok()?;
    Date::from_calendar_date(y, m, p.next()?.parse().ok()?).ok()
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
    use time::{Duration, UtcOffset};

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
            Due::At { at: got, evidence } => {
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
        assert!(matches!(propose_due("domani alle tre", now), Due::Ask(_)));
        assert_eq!(propose_due("Comprare latte pane e uova", now), Due::Nothing);
    }
}
