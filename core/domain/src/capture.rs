//! Capture of a note and the steps a person confirms on it: area and due date.
//!
//! Promoted out of the `synthetic` feature for MVP-1 (roadmap, 2026-12-10): the phone app captures the owner's real
//! notes on the device. Nothing here stores, syncs or authorises; every model-style output is `Proposed` until a
//! person confirms it (README principles 1 and 2).

use crate::{
    Appointment, AreaId, Assertion, CircleId, Confidentiality, Fact, Locator, ObjectHeader,
    ObjectId, PrincipalId, Provenance, ServerVisibility, Source, SourceId, SourceKind, SourceRef,
    Task, TaskStatus, Timestamp, UnsourcedReason,
};

/// Why a capture is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CaptureError {
    /// There is nothing to capture.
    #[error("text to capture must not be blank")]
    BlankText,
    /// A canary marker must never enter a local store (AR-04).
    #[error("canary text must not be captured")]
    CanaryInput,
}

/// Captures text as one proposed `Task` and returns the [`Source`] object it cites, so the citation points at
/// something that exists (AR-06). The area stays unset ("not filed yet").
///
/// # Errors
///
/// [`CaptureError::BlankText`] when `text` is blank, [`CaptureError::CanaryInput`] when it carries a canary marker
/// (see [`has_canary`]).
pub fn capture_text_with_source(
    text: &str,
    circle: CircleId,
    captured_at: Timestamp,
    captured_by: PrincipalId,
) -> Result<(Source, Task), CaptureError> {
    let source = Source {
        id: SourceId::new(),
        circle,
        kind: SourceKind::Text,
        captured_at,
        captured_by,
        confidentiality: Confidentiality::Circle,
        server_visibility: ServerVisibility::EndToEndEncrypted,
    };
    let task = build_task(text, circle, captured_at, source.id)?;
    Ok((source, task))
}

/// A canary marker must never enter a store (AR-04): the written `CANARY-…` form, or the word `canary` followed by
/// one word and a number, which is how speech-to-text renders a spoken marker ("canary vox 1", "canary box one").
/// Real notes run through this too, so the word alone ("the Canary Islands") is accepted.
// ponytail: number words up to ten in Italian and English, the range of the synthetic markers.
#[must_use]
pub fn has_canary(text: &str) -> bool {
    const NUMBER_WORDS: [&str; 20] = [
        "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "uno",
        "due", "tre", "quattro", "cinque", "sei", "sette", "otto", "nove", "dieci",
    ];
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    lower.contains("canary-")
        || words.windows(3).any(|w| {
            w[0] == "canary"
                && (w[2].bytes().all(|b| b.is_ascii_digit()) || NUMBER_WORDS.contains(&w[2]))
        })
}

fn build_task(
    text: &str,
    circle: CircleId,
    captured_at: Timestamp,
    source: SourceId,
) -> Result<Task, CaptureError> {
    if text.trim().is_empty() {
        return Err(CaptureError::BlankText);
    }
    if has_canary(text) {
        return Err(CaptureError::CanaryInput);
    }
    // `Locator::CharSpan` counts characters, not bytes: Italian text is non-ASCII.
    let end = u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
    let source_ref = SourceRef {
        source,
        locator: Some(Locator::CharSpan { start: 0, end }),
        captured_at: captured_at.0,
    };
    let sourced = || Provenance::Sourced {
        first: source_ref.clone(),
        more: vec![],
    };
    Ok(Task {
        header: ObjectHeader {
            id: ObjectId::new(),
            circle,
            confidentiality: Confidentiality::Circle,
            server_visibility: ServerVisibility::EndToEndEncrypted,
            area: None,
            provenance: sourced(),
        },
        title: Fact {
            value: text.to_owned(),
            assertion: Assertion::Proposed,
            provenance: sourced(),
            confidence: None,
        },
        due: None,
        assignees: vec![],
        status: TaskStatus::Open,
        repeat: None,
        appointment: None,
        notices: vec![],
    })
}

/// An area could not be assigned with the evidence the contract requires.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AreaError {
    /// A person's own choice still needs a stated reason.
    #[error("an area confirmation needs a non-blank reason")]
    BlankReason,
}

/// Confirms an area chosen by a person, recording the explicit reason for having no source.
///
/// # Errors
///
/// [`AreaError::BlankReason`] when `reason` is blank.
pub fn confirm_area(task: &Task, area: AreaId, reason: &str) -> Result<Task, AreaError> {
    let reason = UnsourcedReason::new(reason).map_err(|_| AreaError::BlankReason)?;
    let mut confirmed = task.clone();
    confirmed.header.area = Some(Fact {
        value: area,
        assertion: Assertion::Confirmed,
        provenance: Provenance::Unsourced { reason },
        confidence: None,
    });
    Ok(confirmed)
}

/// A due date could not be confirmed with the evidence the contract requires.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DueError {
    /// The captured text has no source to cite (AR-06).
    #[error("a due date needs a source on the captured text")]
    NoSource,
    /// The task has no due date and none was given.
    #[error("the task has no due date")]
    Missing,
    /// The due date was only proposed: a reminder needs a person's confirmation first.
    #[error("the task's due date is only proposed, not confirmed by a person")]
    NotConfirmed,
    /// The due date is not in the future.
    #[error("the due date is not in the future")]
    NotFuture,
}

/// The instant a reminder for `task` is due: `explicit` when given, otherwise the task's own due date, which must
/// have been confirmed by a person. Either way it must be after `now`.
///
/// # Errors
///
/// [`DueError::Missing`], [`DueError::NotConfirmed`] or [`DueError::NotFuture`].
pub fn reminder_due(
    task: &Task,
    explicit: Option<Timestamp>,
    now: Timestamp,
) -> Result<Timestamp, DueError> {
    let due = match (explicit, &task.due) {
        (Some(at), _) => at,
        (None, None) => return Err(DueError::Missing),
        (None, Some(fact)) if fact.assertion != Assertion::Confirmed => {
            return Err(DueError::NotConfirmed);
        }
        (None, Some(fact)) => fact.value,
    };
    if due <= now {
        return Err(DueError::NotFuture);
    }
    Ok(due)
}

/// Records a due date read from the note by the extractor, citing the note (AR-06). The fact is `Proposed`: a
/// reminder cannot be built from it until a person confirms it with [`confirm_due`].
///
/// # Errors
///
/// [`DueError::NoSource`] when the captured text has no source to cite.
pub fn propose_due(task: &Task, due: Timestamp) -> Result<Task, DueError> {
    set_due(task, due, Assertion::Proposed)
}

/// Records a due date a person confirmed, citing the captured note it was read from (AR-06).
///
/// The extractor only proposes; this is called after a person accepted the value, so the fact is
/// `Confirmed`. When the note gave a day but no time, the time is the one the person chose at
/// confirmation: the citation is the note the day came from.
///
/// # Errors
///
/// [`DueError::NoSource`] when the captured text has no source to cite.
pub fn confirm_due(task: &Task, due: Timestamp) -> Result<Task, DueError> {
    set_due(task, due, Assertion::Confirmed)
}

/// Records that a task is an appointment a person confirmed, citing the captured note (AR-06).
///
/// # Errors
///
/// [`DueError::NoSource`] when the captured text has no source to cite.
pub fn confirm_appointment(task: &Task, value: Appointment) -> Result<Task, DueError> {
    let source = task
        .title
        .provenance
        .sources()
        .next()
        .ok_or(DueError::NoSource)?;
    let mut updated = task.clone();
    updated.appointment = Some(Fact {
        value,
        assertion: Assertion::Confirmed,
        provenance: Provenance::Sourced {
            first: source.clone(),
            more: vec![],
        },
        confidence: None,
    });
    Ok(updated)
}

fn set_due(task: &Task, due: Timestamp, assertion: Assertion) -> Result<Task, DueError> {
    let source = task
        .title
        .provenance
        .sources()
        .next()
        .ok_or(DueError::NoSource)?;
    let mut updated = task.clone();
    updated.due = Some(Fact {
        value: due,
        assertion,
        provenance: Provenance::Sourced {
            first: source.clone(),
            more: vec![],
        },
        confidence: None,
    });
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use time::{Duration, OffsetDateTime};

    use super::*;
    use crate::{Envelope, Object};

    const AT: Timestamp = Timestamp(OffsetDateTime::UNIX_EPOCH);

    fn capture(text: &str) -> Result<(Source, Task), CaptureError> {
        capture_text_with_source(text, CircleId::new(), AT, PrincipalId::new())
    }

    #[test]
    fn canary_markers_are_refused_and_ordinary_words_are_not() {
        for marker in [
            "CANARY-1-2",
            "Canary Vox 1, ricordami",
            "canary box one remind me",
            "Remind me: canary, vox one",
        ] {
            assert!(has_canary(marker), "{marker}");
        }
        for note in [
            "Book flights to the Canary Islands in May",
            "buy food for the canary",
            "the canaries sing",
            "comprare il mangime per il canarino",
        ] {
            assert!(!has_canary(note), "{note}");
        }
    }

    #[test]
    fn a_capture_is_a_proposed_task_that_cites_a_source_that_exists() {
        let text = "Synthetic: perché è qui";
        let (source, task) = capture(text).unwrap();
        assert_eq!(
            (source.circle, source.kind),
            (task.header.circle, SourceKind::Text)
        );
        assert_eq!(
            (task.title.assertion, task.status),
            (Assertion::Proposed, TaskStatus::Open)
        );
        assert!(task.header.area.is_none() && task.due.is_none() && task.assignees.is_empty());
        let refs: Vec<_> = task.title.provenance.sources().collect();
        assert_eq!(
            (refs.len(), refs[0].source, refs[0].captured_at),
            (1, source.id, AT.0)
        );
        // Characters, not bytes.
        let end = u32::try_from(text.chars().count()).unwrap();
        assert_eq!(refs[0].locator, Some(Locator::CharSpan { start: 0, end }));
        assert!(text.len() > text.chars().count());
        assert!(Envelope::new(Object::Source(source)).is_ok());
        let stored = Envelope::new(Object::Task(task)).unwrap();
        let json = serde_json::to_string(&stored).unwrap();
        assert_eq!(serde_json::from_str::<Envelope>(&json).unwrap(), stored);
    }

    #[test]
    fn blank_and_canary_text_is_refused() {
        assert_eq!(capture("  \n ").unwrap_err(), CaptureError::BlankText);
        assert_eq!(
            capture("CANARY-1-2").unwrap_err(),
            CaptureError::CanaryInput
        );
    }

    #[test]
    fn a_chosen_area_states_its_reason() {
        let (_, task) = capture("Synthetic: call Anna").unwrap();
        let area = AreaId::new();
        let confirmed = confirm_area(&task, area, "chosen by user").unwrap();
        let fact = confirmed.header.area.as_ref().unwrap();
        assert_eq!((fact.value, fact.assertion), (area, Assertion::Confirmed));
        assert!(matches!(fact.provenance, Provenance::Unsourced { .. }));
        assert!(Envelope::new(Object::Task(confirmed)).is_ok());
        assert_eq!(confirm_area(&task, area, "  "), Err(AreaError::BlankReason));
    }

    #[test]
    fn a_confirmed_due_date_cites_the_note() {
        let (source, task) = capture("Synthetic: call the dentist tomorrow at ten").unwrap();
        let due = Timestamp(AT.0 + Duration::days(1));
        let confirmed = confirm_due(&task, due).unwrap();
        let fact = confirmed.due.as_ref().unwrap();
        assert_eq!((fact.value, fact.assertion), (due, Assertion::Confirmed));
        assert_eq!(fact.provenance.sources().next().unwrap().source, source.id);
        assert!(Envelope::new(Object::Task(confirmed.clone())).is_ok());

        let before = Timestamp(due.0 - Duration::hours(1));
        assert_eq!(reminder_due(&confirmed, None, before), Ok(due));
        assert_eq!(
            reminder_due(&confirmed, None, due),
            Err(DueError::NotFuture)
        );
        assert_eq!(reminder_due(&task, None, before), Err(DueError::Missing));
        let explicit = Timestamp(due.0 + Duration::hours(1));
        assert_eq!(reminder_due(&task, Some(explicit), before), Ok(explicit));
        let proposed = propose_due(&task, due).unwrap();
        assert_eq!(
            reminder_due(&proposed, None, before),
            Err(DueError::NotConfirmed)
        );
    }
}
