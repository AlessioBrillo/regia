//! Capture of a note and the steps a person confirms on it: area, due date, action proposal.
//!
//! Promoted out of the `synthetic` feature for MVP-1 (roadmap, 2026-12-10): the phone app captures the owner's real
//! notes on the device. Nothing here stores, syncs or authorises; every model-style output is `Proposed` until a
//! person confirms it (README principles 1 and 2).

use crate::{
    ActionProposal, ActionType, ApprovalRequirement, AreaId, Assertion, BlankValue, CircleId,
    Confidentiality, Fact, IdempotencyKey, Locator, ObjectHeader, ObjectId, Payload,
    PolicyContextHash, PrincipalId, Provenance, Reversibility, RiskClass, ServerVisibility, Source,
    SourceId, SourceKind, SourceRef, Task, TaskStatus, Timestamp, UnsourcedReason,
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
    /// A voice citation needs a time span that ends after it starts.
    #[error("a voice time span must end after it starts")]
    EmptySpan,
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
    let task = build_task(text, circle, captured_at, source.id, None)?;
    Ok((source, task))
}

/// Captures the transcript of a voice note: a `Source` of kind `Voice` and a task whose citation is the
/// time span of the audio. The audio itself is never stored here; the transcript stays the auditable
/// intermediate.
///
/// # Errors
///
/// [`CaptureError::EmptySpan`] when the span is empty or reversed, otherwise as
/// [`capture_text_with_source`] (a canary in the transcript is refused like typed text).
pub fn capture_voice_in_circle(
    transcript: &str,
    span_ms: (u32, u32),
    circle: CircleId,
    captured_at: Timestamp,
    captured_by: PrincipalId,
) -> Result<(Source, Task), CaptureError> {
    if span_ms.1 <= span_ms.0 {
        return Err(CaptureError::EmptySpan);
    }
    let source = Source {
        id: SourceId::new(),
        circle,
        kind: SourceKind::Voice,
        captured_at,
        captured_by,
        confidentiality: Confidentiality::Circle,
        server_visibility: ServerVisibility::EndToEndEncrypted,
    };
    let locator = Locator::TimeSpan {
        start_ms: span_ms.0,
        end_ms: span_ms.1,
    };
    let task = build_task(transcript, circle, captured_at, source.id, Some(locator))?;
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

pub(crate) fn build_task(
    text: &str,
    circle: CircleId,
    captured_at: Timestamp,
    source: SourceId,
    locator: Option<Locator>,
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
        locator: locator.or(Some(Locator::CharSpan { start: 0, end })),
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
    })
}

/// An area could not be assigned with the evidence the contract requires.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AreaError {
    /// A model-style proposal without a source is unrepresentable (AR-06).
    #[error("a proposed area needs a source on the captured text")]
    NoSource,
    /// A person's own choice still needs a stated reason.
    #[error("an area confirmation needs a non-blank reason")]
    BlankReason,
    /// Only a proposed area can be confirmed as it stands.
    #[error("the task has no proposed area to confirm")]
    NotProposed,
}

/// Proposes an area for a captured task, citing the source of the captured text.
///
/// The area is *proposed*, never confirmed: a person must accept it explicitly. No model is
/// involved and no AI-01 decision is ratified here.
///
/// # Errors
///
/// [`AreaError::NoSource`] when the captured text has no source to cite.
pub fn propose_area(task: &Task, area: AreaId) -> Result<Task, AreaError> {
    let source = task
        .title
        .provenance
        .sources()
        .next()
        .ok_or(AreaError::NoSource)?;
    let mut proposed = task.clone();
    proposed.header.area = Some(Fact {
        value: area,
        assertion: Assertion::Proposed,
        provenance: Provenance::Sourced {
            first: source.clone(),
            more: vec![],
        },
        confidence: None,
    });
    Ok(proposed)
}

/// Confirms the area that was proposed, keeping the evidence the proposal cited (AR-06).
///
/// # Errors
///
/// [`AreaError::NotProposed`] when the task has no area, or its area is already confirmed.
pub fn confirm_proposed(task: &Task) -> Result<Task, AreaError> {
    let mut confirmed = task.clone();
    match confirmed.header.area.as_mut() {
        Some(area) if area.assertion == Assertion::Proposed => {
            area.assertion = Assertion::Confirmed;
            Ok(confirmed)
        }
        _ => Err(AreaError::NotProposed),
    }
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

/// An action proposal could not be built from a captured task.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ActionError {
    /// A model-style proposal without a source is unrepresentable (AR-06).
    #[error("a proposed action needs a source on the captured text")]
    NoSource,
    /// A caller-supplied field was blank.
    #[error(transparent)]
    BlankValue(#[from] BlankValue),
}

/// Caller-supplied declarations for one proposed action, kept opaque and non-cryptographic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionDraft<'a> {
    /// Declared action class, for example `create_task`.
    pub action_type: &'a str,
    /// Caller-supplied fingerprint of the policy context.
    pub policy_context_hash: &'a str,
    /// Stable key an executor must use to make retries safe.
    pub idempotency_key: &'a str,
    /// Declared risk class.
    pub risk_class: RiskClass,
    /// Declared reversibility.
    pub reversibility: Reversibility,
    /// Latest instant at which this proposal is valid.
    pub expires_at: Timestamp,
}

/// Proposes one local action from a captured task, citing the capture as evidence.
///
/// This is a deterministic demo rule, not a model call, a policy decision or a workflow
/// runtime: the caller supplies the opaque hashes and the policy decision separately
/// ([`crate::workflow`]; ADR-007 is still proposed). No cryptographic primitive is used.
///
/// # Errors
///
/// [`ActionError::NoSource`] when the captured title has no source, or
/// [`ActionError::BlankValue`] when a caller-supplied field is blank.
pub fn propose_action_for_task(
    task: &Task,
    requester: PrincipalId,
    draft: ActionDraft<'_>,
) -> Result<ActionProposal, ActionError> {
    let source = task
        .title
        .provenance
        .sources()
        .next()
        .ok_or(ActionError::NoSource)?
        .clone();
    Ok(ActionProposal {
        id: ObjectId::new(),
        requester,
        target_circle: task.header.circle,
        action_type: ActionType::new(draft.action_type)?,
        target_resource_refs: vec![task.header.id],
        proposed_payload: Payload::new(task.title.value.clone()),
        source_refs: vec![source],
        policy_context_hash: PolicyContextHash::new(draft.policy_context_hash)?,
        risk_class: draft.risk_class,
        reversibility: draft.reversibility,
        idempotency_key: IdempotencyKey::new(draft.idempotency_key)?,
        expires_at: draft.expires_at,
        approval_requirement: ApprovalRequirement::Required,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
