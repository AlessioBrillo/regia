//! DAT-01 synthetic dataset generator (WP0 benchmark plan, `docs/experiments/DAT-01-data-model-sync.md`).
//!
//! The output is a pure function of `(seed, profile)`: same input, same bytes. The example
//! `dat01` prints it as one JSON `Envelope` per line; the DAT-01 spike consumes it directly.
//!
//! Everything is synthetic. Objects labelled `restricted` or `secret` carry a `CANARY-<circle>-<n>`
//! marker in their title: leakage tests (AR-04) search indexes, logs, caches and notifications
//! for it, and any hit outside an authorised view is a failure.
//!
//! `ponytail:` the PRNG is `splitmix64`, fine for fixtures and never for anything secret.

/// Read-only, circle-scoped views of the content-free audit and reminder stores.
pub mod inspect;
/// Demo-only helpers for the examples' JSONL stores, including refused-line counting.
pub mod jsonl;
/// Read-only verification of the generated stores, shared by the test harness and the `verify`
/// example so the invariants have a single source of truth.
pub mod verify;

use crate::{
    ActionProposal, ActionType, ApprovalRequirement, AreaId, Assertion, BlankValue, Circle,
    CircleId, Confidence, Confidentiality, DateRole, DatedValue, Document, Envelope, Event, Fact,
    IdempotencyKey, Locator, Membership, Object, ObjectHeader, ObjectId, Payload, Person, PersonId,
    PolicyContextHash, PrincipalId, Provenance, Reversibility, RiskClass, Role, ServerVisibility,
    Source, SourceId, SourceKind, SourceRef, Task, TaskStatus, Timestamp, UnsourcedReason,
};
use time::OffsetDateTime;
use uuid::{Builder, Uuid};

/// Cardinalities of a dataset. Declared in the experiment card; keep both in sync.
pub struct Profile {
    /// Profile name (`small` or `large`).
    pub name: &'static str,
    principals: usize,
    extra_persons: usize,
    circles: usize,
    sources_per_circle: usize,
    objects_per_circle: usize,
}

/// 6 circles, 76 lines at seed 42.
pub const SMALL: Profile = Profile {
    name: "small",
    principals: 4,
    extra_persons: 3,
    circles: 6,
    sources_per_circle: 2,
    objects_per_circle: 6,
};

/// 40 circles, about 6 650 lines.
pub const LARGE: Profile = Profile {
    name: "large",
    principals: 50,
    extra_persons: 40,
    circles: 40,
    sources_per_circle: 10,
    objects_per_circle: 150,
};

/// 2026-10-26T00:00:00Z. Fixed so output never depends on the wall clock.
const BASE_SECS: i64 = 1_793_000_000;
const BASE_MS: u64 = 1_793_000_000_000;
const DAY: i64 = 86_400;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `0..n` (`n` is clamped to at least 1).
    fn below(&mut self, n: u32) -> u32 {
        u32::try_from(self.next() % u64::from(n.max(1))).unwrap_or(0)
    }

    fn idx(&mut self, len: usize) -> usize {
        usize::try_from(self.below(u32::try_from(len).unwrap_or(u32::MAX))).unwrap_or(0)
    }

    fn chance(&mut self, percent: u32) -> bool {
        self.below(100) < percent
    }
}

struct CircleInfo {
    id: CircleId,
    index: usize,
    sources: Vec<(SourceId, OffsetDateTime)>,
    persons: Vec<PersonId>,
}

struct Gen {
    rng: Rng,
    clock: u64,
    out: Vec<Envelope>,
}

impl Gen {
    fn push(&mut self, object: Object) {
        match Envelope::new(object) {
            Ok(e) => self.out.push(e),
            Err(e) => panic!("generator produced an invalid object: {e}"),
        }
    }

    /// A fresh time-ordered `UUIDv7`, deterministic in the seed.
    fn uuid(&mut self) -> Uuid {
        self.clock += 1;
        let mut tail = [0u8; 10];
        for chunk in tail.chunks_mut(8) {
            let bytes = self.rng.next().to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
        Builder::from_unix_timestamp_millis(BASE_MS + self.clock, &tail).into_uuid()
    }

    fn id<T: TryFrom<Uuid>>(&mut self) -> T {
        let u = self.uuid();
        T::try_from(u).unwrap_or_else(|_| unreachable!("the builder sets version 7"))
    }

    fn instant(&mut self, from_secs: i64, span_days: u32) -> OffsetDateTime {
        let secs = from_secs
            + i64::from(self.rng.below(span_days)) * DAY
            + i64::from(self.rng.below(86_400));
        OffsetDateTime::from_unix_timestamp(secs).unwrap_or_else(|_| unreachable!("in range"))
    }

    fn label(&mut self) -> Confidentiality {
        match self.rng.below(10) {
            0..=1 => Confidentiality::Public,
            2..=5 => Confidentiality::Circle,
            6..=7 => Confidentiality::Restricted,
            _ => Confidentiality::Secret,
        }
    }

    /// `restricted` and `secret` never leave the device readable (report §4.5, label rules).
    fn visibility(&mut self, label: Confidentiality) -> ServerVisibility {
        if label >= Confidentiality::Restricted {
            return ServerVisibility::EndToEndEncrypted;
        }
        match self.rng.below(3) {
            0 => ServerVisibility::ServerReadable,
            1 => ServerVisibility::EndToEndEncrypted,
            _ => ServerVisibility::TransientWorker,
        }
    }

    fn provenance(&mut self, circle: &CircleInfo) -> Provenance {
        if circle.sources.is_empty() || !self.rng.chance(70) {
            let reasons = ["typed by user", "imported test fixture", "derived by rule"];
            let reason = reasons[self.rng.idx(reasons.len())];
            return Provenance::Unsourced {
                reason: UnsourcedReason::new(reason).unwrap_or_else(|_| unreachable!("non-blank")),
            };
        }
        let first = self.source_ref(circle);
        let more = if self.rng.chance(20) {
            vec![self.source_ref(circle)]
        } else {
            vec![]
        };
        Provenance::Sourced { first, more }
    }

    fn source_ref(&mut self, circle: &CircleInfo) -> SourceRef {
        let (source, captured_at) = circle.sources[self.rng.idx(circle.sources.len())];
        let locator = if self.rng.chance(50) {
            Locator::Page(1 + self.rng.below(20))
        } else {
            let start = self.rng.below(500);
            Locator::CharSpan {
                start,
                end: start + 1 + self.rng.below(100),
            }
        };
        SourceRef {
            source,
            locator: Some(locator),
            captured_at,
        }
    }

    fn fact<T>(&mut self, value: T, circle: &CircleInfo) -> Fact<T> {
        let provenance = self.provenance(circle);
        let sourced = matches!(provenance, Provenance::Sourced { .. });
        Fact {
            value,
            assertion: if sourced {
                Assertion::Proposed
            } else {
                Assertion::Confirmed
            },
            confidence: sourced
                .then(|| {
                    Confidence::new(500 + u16::try_from(self.rng.below(501)).unwrap_or(0)).ok()
                })
                .flatten(),
            provenance,
        }
    }

    fn header(&mut self, circle: &CircleInfo, label: Confidentiality) -> ObjectHeader {
        ObjectHeader {
            id: self.id::<ObjectId>(),
            circle: circle.id,
            confidentiality: label,
            server_visibility: self.visibility(label),
            area: None,
            provenance: self.provenance(circle),
        }
    }

    fn timestamp(&mut self, from_secs: i64, span_days: u32) -> Timestamp {
        Timestamp(self.instant(from_secs, span_days))
    }
}

/// `Synthetic <noun> #<n>`, plus a canary when the label is `restricted` or `secret`.
fn title(noun: &str, circle: usize, n: usize, label: Confidentiality) -> String {
    if label >= Confidentiality::Restricted {
        format!("Synthetic {noun} #{n} CANARY-{circle}-{n}")
    } else {
        format!("Synthetic {noun} #{n}")
    }
}

/// Generates the dataset: validated envelopes, in dependency order.
#[must_use]
pub fn generate(seed: u64, p: &Profile) -> Vec<Envelope> {
    let mut g = Gen {
        rng: Rng(seed),
        clock: 0,
        out: Vec::new(),
    };
    let principals: Vec<PrincipalId> = (0..p.principals).map(|_| g.id()).collect();

    // Circles: the first four form a chain so nesting depth is at least 3.
    let mut circles: Vec<CircleInfo> = Vec::new();
    for index in 0..p.circles {
        let id: CircleId = g.id();
        let parent = match index {
            0 => None,
            1..=3 => Some(circles[index - 1].id),
            _ => Some(circles[g.rng.idx(index)].id),
        };
        g.push(Object::Circle(Circle {
            id,
            name: format!("Synthetic Circle {index:02}"),
            parent,
        }));
        circles.push(CircleInfo {
            id,
            index,
            sources: vec![],
            persons: vec![],
        });
    }

    memberships(&mut g, &circles, &principals);
    sources(&mut g, &mut circles, &principals, p.sources_per_circle);
    persons(
        &mut g,
        &mut circles,
        &principals,
        p.principals + p.extra_persons,
    );

    for circle in &circles {
        for n in 0..p.objects_per_circle {
            let label = g.label();
            let header = g.header(circle, label);
            let t = title("item", circle.index, n, label);
            let object = match n % 3 {
                0 => task(&mut g, circle, header, t),
                1 => event(&mut g, circle, header, t),
                _ => document(&mut g, circle, header, t),
            };
            g.push(object);
        }
    }
    g.out
}

/// One owner plus up to 3 other distinct principals per circle.
fn memberships(g: &mut Gen, circles: &[CircleInfo], principals: &[PrincipalId]) {
    for circle in circles {
        let mut members = vec![(principals[g.rng.idx(principals.len())], Role::Owner)];
        for _ in 0..=g.rng.below(3) {
            let candidate = principals[g.rng.idx(principals.len())];
            if members.iter().all(|(m, _)| *m != candidate) {
                let role = if g.rng.chance(70) {
                    Role::Member
                } else {
                    Role::Guest
                };
                members.push((candidate, role));
            }
        }
        for (principal, role) in members {
            let since = g.timestamp(BASE_SECS - 90 * DAY, 60);
            g.push(Object::Membership(Membership {
                circle: circle.id,
                principal,
                role,
                since,
            }));
        }
    }
}

fn sources(g: &mut Gen, circles: &mut [CircleInfo], principals: &[PrincipalId], per_circle: usize) {
    let kinds = [
        SourceKind::Text,
        SourceKind::Pdf,
        SourceKind::Image,
        SourceKind::Email,
        SourceKind::Voice,
    ];
    for circle in circles {
        for n in 0..per_circle {
            let id: SourceId = g.id();
            let captured_at = g.instant(BASE_SECS - 30 * DAY, 30);
            let confidentiality = g.label();
            let source = Source {
                id,
                circle: circle.id,
                kind: kinds[(circle.index + n) % kinds.len()],
                captured_at: Timestamp(captured_at),
                captured_by: principals[g.rng.idx(principals.len())],
                confidentiality,
                server_visibility: g.visibility(confidentiality),
            };
            g.push(Object::Source(source));
            circle.sources.push((id, captured_at));
        }
    }
}

/// Principal-backed persons first, then people without an account (e.g. children).
/// A person's identity is its object id; `PersonId` is the same UUID (schema v0).
fn persons(g: &mut Gen, circles: &mut [CircleInfo], principals: &[PrincipalId], count: usize) {
    let n_circles = circles.len();
    for k in 0..count {
        let circle = &mut circles[k % n_circles];
        let label = g.label();
        let header = g.header(circle, label);
        let person_id =
            PersonId::try_from(header.id.as_uuid()).unwrap_or_else(|_| unreachable!("v7"));
        let display_name = g.fact(format!("Persona-{k:03}"), circle);
        g.push(Object::Person(Person {
            header,
            display_name,
            principal: principals.get(k).copied(),
        }));
        circle.persons.push(person_id);
    }
}

fn people(g: &mut Gen, circle: &CircleInfo) -> Vec<Fact<PersonId>> {
    if circle.persons.is_empty() {
        return vec![];
    }
    (0..g.rng.below(3))
        .map(|_| {
            let person = circle.persons[g.rng.idx(circle.persons.len())];
            g.fact(person, circle)
        })
        .collect()
}

fn task(g: &mut Gen, circle: &CircleInfo, header: ObjectHeader, title: String) -> Object {
    let due = if g.rng.chance(60) {
        let at = g.timestamp(BASE_SECS, 90);
        Some(g.fact(at, circle))
    } else {
        None
    };
    let status = match g.rng.below(3) {
        0 => TaskStatus::Open,
        1 => TaskStatus::Done,
        _ => TaskStatus::Cancelled,
    };
    Object::Task(Task {
        title: g.fact(title, circle),
        due,
        assignees: people(g, circle),
        status,
        header,
    })
}

fn event(g: &mut Gen, circle: &CircleInfo, header: ObjectHeader, title: String) -> Object {
    let start = g.instant(BASE_SECS, 90);
    let ends_at = if g.rng.chance(60) {
        let end = start + time::Duration::minutes(i64::from(30 + g.rng.below(150)));
        Some(g.fact(Timestamp(end), circle))
    } else {
        None
    };
    Object::Event(Event {
        title: g.fact(title, circle),
        starts_at: g.fact(Timestamp(start), circle),
        ends_at,
        participants: people(g, circle),
        header,
    })
}

fn document(g: &mut Gen, circle: &CircleInfo, header: ObjectHeader, title: String) -> Object {
    let roles = [
        DateRole::Issued,
        DateRole::Due,
        DateRole::Appointment,
        DateRole::Payment,
    ];
    let dates = (0..=g.rng.below(2))
        .map(|_| {
            let role = roles[g.rng.idx(roles.len())];
            let at = g.timestamp(BASE_SECS - 30 * DAY, 120);
            g.fact(DatedValue { role, at }, circle)
        })
        .collect();
    let source = if circle.sources.is_empty() {
        g.id()
    } else {
        circle.sources[g.rng.idx(circle.sources.len())].0
    };
    Object::Document(Document {
        title: g.fact(title, circle),
        source,
        dates,
        header,
    })
}

// --- Local demo slice: synthetic capture -> cited query. -------------------------------
// A demo of the domain contract, not a storage/sync decision (ADR-002/003 remain open).

/// Why a synthetic capture is refused.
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

/// Captures synthetic text as one proposed `Task` whose header and title cite the text.
///
/// The `SourceId` is generated here and no `Source` envelope is emitted: the locator spans the
/// whole captured text, so the citation resolves without a second object. The area stays unset
/// ("not filed yet"); area assignment is AI-01 increment 2.
///
/// # Errors
///
/// [`CaptureError::BlankText`] when `text` is blank, [`CaptureError::CanaryInput`] when it
/// contains a `CANARY-` marker or the word `canary`, in any case.
pub fn capture_text(text: &str, captured_at: Timestamp) -> Result<Task, CaptureError> {
    capture_text_in_circle(text, CircleId::new(), captured_at)
}

/// Captures text into a chosen circle, so the demo query can be scoped to it. Ids are new on every call.
///
/// # Errors
///
/// [`CaptureError::BlankText`] when `text` is blank, [`CaptureError::CanaryInput`] when it
/// contains a `CANARY-` marker.
pub fn capture_text_in_circle(
    text: &str,
    circle: CircleId,
    captured_at: Timestamp,
) -> Result<Task, CaptureError> {
    build_task(text, circle, captured_at, SourceId::new(), None)
}

/// Like [`capture_text_in_circle`], but also returns the [`Source`] object the task cites, so the
/// citation points at something that exists (AR-06).
///
/// # Errors
///
/// Same as [`capture_text_in_circle`].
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
/// [`capture_text_in_circle`] (a canary in the transcript is refused like typed text).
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

/// Speech-to-text drops the hyphen and the case of a spoken marker ("canary vox 1"), so the word alone
/// is refused, for typed and spoken input alike. A false positive costs one retyped note; a miss stores a canary.
fn has_canary(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("canary-")
        || lower
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word == "canary")
}

fn build_task(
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
    #[error("the task has no due date: confirm one with extract, or pass --due-at")]
    Missing,
    /// The due date was only proposed: a reminder needs a person's confirmation first.
    #[error("the task's due date is only proposed: confirm it with extract")]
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
    let source = task
        .title
        .provenance
        .sources()
        .next()
        .ok_or(DueError::NoSource)?;
    let mut confirmed = task.clone();
    confirmed.due = Some(Fact {
        value: due,
        assertion: Assertion::Confirmed,
        provenance: Provenance::Sourced {
            first: source.clone(),
            more: vec![],
        },
        confidence: None,
    });
    Ok(confirmed)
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

/// One object found by [`search_envelopes`], with the evidence of the matching field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    /// Stable id of the object as text: typed id kinds differ per object.
    pub id: String,
    /// Primary area, or `None` for "not filed yet".
    pub area: Option<AreaId>,
    /// Whether the area was proposed or confirmed, when one was assigned.
    pub area_assertion: Option<Assertion>,
    /// Text of the matching field.
    pub text: String,
    /// Sources cited by the matching field, in order.
    pub sources: Vec<SourceRef>,
    /// Explicit reason when the field has no source.
    pub unsourced: Option<String>,
}

/// Outcome of scanning a JSONL demo store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchReport {
    /// Matches in file order.
    pub matches: Vec<SearchMatch>,
    /// Lines that were not valid envelopes: refused and counted, never skipped silently.
    pub refused: usize,
}

/// Scans envelopes in order, case-insensitively, with evidence for every match.
///
/// `None` entries are lines that could not be parsed: they are counted in
/// [`SearchReport::refused`], never silently dropped. Parsing stays in the example because
/// `serde_json` is a dev-dependency of this crate. This is a linear scan, not an index, and
/// decides nothing about ADR-011.
#[must_use]
pub fn search_envelopes<'a, I>(envelopes: I, needle: &str) -> SearchReport
where
    I: IntoIterator<Item = Option<&'a Envelope>>,
{
    let needle = needle.to_lowercase();
    let mut matches = Vec::new();
    let mut refused = 0;
    for envelope in envelopes {
        let Some(envelope) = envelope else {
            refused += 1;
            continue;
        };
        if let Some(found) = describe(envelope, &needle) {
            matches.push(found);
        }
    }
    SearchReport { matches, refused }
}

fn describe(envelope: &Envelope, needle: &str) -> Option<SearchMatch> {
    let (id, area, area_assertion, text, evidence) = match envelope.object() {
        Object::Task(t) => (
            t.header.id.to_string(),
            t.header.area.as_ref().map(|area| area.value),
            t.header.area.as_ref().map(|area| area.assertion),
            t.title.value.as_str(),
            Some(&t.title.provenance),
        ),
        Object::Event(e) => (
            e.header.id.to_string(),
            e.header.area.as_ref().map(|area| area.value),
            e.header.area.as_ref().map(|area| area.assertion),
            e.title.value.as_str(),
            Some(&e.title.provenance),
        ),
        Object::Document(d) => (
            d.header.id.to_string(),
            d.header.area.as_ref().map(|area| area.value),
            d.header.area.as_ref().map(|area| area.assertion),
            d.title.value.as_str(),
            Some(&d.title.provenance),
        ),
        Object::Person(p) => (
            p.header.id.to_string(),
            p.header.area.as_ref().map(|area| area.value),
            p.header.area.as_ref().map(|area| area.assertion),
            p.display_name.value.as_str(),
            Some(&p.display_name.provenance),
        ),
        Object::Circle(c) => (c.id.to_string(), None, None, c.name.as_str(), None),
        Object::Area(a) => (a.id.to_string(), None, None, a.name.as_str(), None),
        Object::Membership(_) | Object::Source(_) => return None,
    };
    if !text.to_lowercase().contains(needle) {
        return None;
    }
    let (sources, unsourced) = match evidence {
        Some(Provenance::Sourced { first, more }) => {
            let mut all = vec![first.clone()];
            all.extend(more.iter().cloned());
            (all, None)
        }
        Some(Provenance::Unsourced { reason }) => (vec![], Some(reason.as_str().to_owned())),
        None => (vec![], None),
    };
    Some(SearchMatch {
        id,
        area,
        area_assertion,
        text: text.to_owned(),
        sources,
        unsourced,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use serde_json::Value;

    use super::*;

    fn draft<'a>(
        action: &'a str,
        policy: &'a str,
        idem: &'a str,
        at: Timestamp,
    ) -> ActionDraft<'a> {
        ActionDraft {
            action_type: action,
            policy_context_hash: policy,
            idempotency_key: idem,
            risk_class: RiskClass::Low,
            reversibility: Reversibility::Cancellable,
            expires_at: at,
        }
    }

    fn lines(seed: u64, p: &Profile) -> Vec<String> {
        generate(seed, p)
            .iter()
            .map(|e| serde_json::to_string(e).unwrap())
            .collect()
    }

    fn values(seed: u64, p: &Profile) -> Vec<Value> {
        lines(seed, p)
            .iter()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    fn of_type<'a>(vs: &'a [Value], t: &'a str) -> impl Iterator<Item = &'a Value> {
        vs.iter()
            .map(|v| &v["object"])
            .filter(move |o| o["type"] == t)
    }

    fn collect_sources(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                for (k, v) in m {
                    if k == "source" {
                        out.push(v.as_str().unwrap().to_owned());
                    } else {
                        collect_sources(v, out);
                    }
                }
            }
            Value::Array(a) => a.iter().for_each(|v| collect_sources(v, out)),
            _ => {}
        }
    }

    #[test]
    fn same_seed_same_bytes_other_seed_differs() {
        assert_eq!(lines(42, &SMALL), lines(42, &SMALL));
        assert_ne!(lines(42, &SMALL), lines(43, &SMALL));
    }

    #[test]
    fn every_line_reparses_as_an_envelope() {
        for p in [&SMALL, &LARGE] {
            for line in lines(7, p) {
                let env: Envelope = serde_json::from_str(&line).unwrap();
                assert_eq!(serde_json::to_string(&env).unwrap(), line, "{}", p.name);
            }
        }
    }

    #[test]
    fn cardinalities_match_the_declared_profile() {
        for p in [&SMALL, &LARGE] {
            let vs = values(1, p);
            assert_eq!(of_type(&vs, "circle").count(), p.circles);
            assert_eq!(
                of_type(&vs, "source").count(),
                p.circles * p.sources_per_circle
            );
            assert_eq!(
                of_type(&vs, "person").count(),
                p.principals + p.extra_persons
            );
            let objects = ["task", "event", "document"]
                .iter()
                .map(|t| of_type(&vs, t).count())
                .sum::<usize>();
            assert_eq!(objects, p.circles * p.objects_per_circle);
        }
    }

    #[test]
    fn ids_are_unique() {
        let vs = values(3, &LARGE);
        let mut seen = HashSet::new();
        for o in vs.iter().map(|v| &v["object"]) {
            let id = if o["type"] == "circle" || o["type"] == "source" {
                &o["id"]
            } else {
                &o["header"]["id"]
            };
            if !id.is_null() {
                assert!(seen.insert(id.as_str().unwrap().to_owned()));
            }
        }
    }

    #[test]
    fn references_resolve_and_never_cross_circles() {
        for seed in [1, 2, 3] {
            let vs = values(seed, &SMALL);
            let circles: HashSet<&str> = of_type(&vs, "circle")
                .map(|c| c["id"].as_str().unwrap())
                .collect();
            for c in of_type(&vs, "circle") {
                if let Some(parent) = c["parent"].as_str() {
                    assert!(circles.contains(parent));
                }
            }
            let source_circle: HashMap<&str, &str> = of_type(&vs, "source")
                .map(|s| (s["id"].as_str().unwrap(), s["circle"].as_str().unwrap()))
                .collect();
            let person_circle: HashMap<&str, &str> = of_type(&vs, "person")
                .map(|p| {
                    (
                        p["header"]["id"].as_str().unwrap(),
                        p["header"]["circle"].as_str().unwrap(),
                    )
                })
                .collect();
            for m in of_type(&vs, "membership") {
                assert!(circles.contains(m["circle"].as_str().unwrap()));
            }
            for o in vs
                .iter()
                .map(|v| &v["object"])
                .filter(|o| !o["header"].is_null())
            {
                let circle = o["header"]["circle"].as_str().unwrap();
                assert!(circles.contains(circle));
                let mut refs = vec![];
                collect_sources(o, &mut refs);
                for s in refs {
                    assert_eq!(
                        source_circle.get(s.as_str()),
                        Some(&circle),
                        "source {s} must exist in the same circle"
                    );
                }
                for key in ["assignees", "participants"] {
                    for f in o[key].as_array().into_iter().flatten() {
                        assert_eq!(
                            person_circle.get(f["value"].as_str().unwrap()),
                            Some(&circle)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn covers_every_label_visibility_kind_and_date_role() {
        for seed in [1, 2, 3] {
            let vs = values(seed, &SMALL);
            let objs: Vec<&Value> = vs.iter().map(|v| &v["object"]).collect();
            let field = |key: &str| -> HashSet<String> {
                objs.iter()
                    .flat_map(|o| [&o[key], &o["header"][key]])
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect()
            };
            assert_eq!(field("confidentiality").len(), 4);
            assert_eq!(field("server_visibility").len(), 3);
            assert_eq!(
                of_type(&vs, "source")
                    .map(|s| s["kind"].as_str().unwrap())
                    .collect::<HashSet<_>>()
                    .len(),
                5
            );
            let roles: HashSet<_> = of_type(&vs, "document")
                .flat_map(|d| {
                    d["dates"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|f| f["value"]["role"].as_str().unwrap())
                })
                .collect();
            assert!(!roles.is_empty());
        }
        let vs = values(1, &LARGE);
        let roles: HashSet<_> = of_type(&vs, "document")
            .flat_map(|d| {
                d["dates"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|f| f["value"]["role"].as_str().unwrap())
            })
            .collect();
        assert_eq!(roles.len(), 4);
    }

    fn depth<'a>(parent: &HashMap<&'a str, Option<&'a str>>, mut id: &'a str) -> u32 {
        let mut d = 0;
        while let Some(Some(p)) = parent.get(id) {
            id = p;
            d += 1;
        }
        d
    }

    #[test]
    fn nesting_depth_is_at_least_three() {
        let vs = values(9, &SMALL);
        let parent: HashMap<&str, Option<&str>> = of_type(&vs, "circle")
            .map(|c| (c["id"].as_str().unwrap(), c["parent"].as_str()))
            .collect();
        assert!(parent.keys().map(|k| depth(&parent, k)).max().unwrap() >= 3);
    }

    #[test]
    fn canary_marks_exactly_restricted_and_secret_and_they_are_never_server_readable() {
        for seed in [1, 2] {
            let vs = values(seed, &SMALL);
            let mut canaries = 0;
            for o in vs
                .iter()
                .map(|v| &v["object"])
                .filter(|o| !o["header"].is_null())
            {
                let label = o["header"]["confidentiality"].as_str().unwrap();
                let restricted = label == "restricted" || label == "secret";
                if restricted {
                    assert_eq!(o["header"]["server_visibility"], "end_to_end_encrypted");
                }
                if o["type"] == "person" {
                    continue; // names are `Persona-NNN`, not titled
                }
                let t = o["title"]["value"].as_str().unwrap();
                assert_eq!(t.contains("CANARY-"), restricted, "{t}");
                canaries += usize::from(restricted);
            }
            assert!(canaries > 0);
        }
    }

    #[test]
    fn capture_yields_a_proposed_task_with_a_citation_and_no_area() {
        let text = "Synthetic: call Anna tomorrow";
        let at = Timestamp(OffsetDateTime::from_unix_timestamp(BASE_SECS).unwrap());
        let task = capture_text(text, at).unwrap();
        let envelope = Envelope::new(Object::Task(task.clone())).unwrap();

        assert_eq!(task.title.assertion, Assertion::Proposed);
        assert_eq!(task.title.value, text);
        assert!(task.header.area.is_none());
        assert_eq!(task.header.provenance.sources().count(), 1);
        let refs: Vec<_> = task.title.provenance.sources().collect();
        assert_eq!(refs.len(), 1);
        assert_eq!(
            refs[0].locator,
            Some(Locator::CharSpan {
                start: 0,
                end: u32::try_from(text.chars().count()).unwrap()
            })
        );
        assert_eq!(refs[0].captured_at, at.0);
        assert_eq!(task.status, TaskStatus::Open);
        assert!(task.due.is_none());
        assert!(task.assignees.is_empty());
        assert_eq!(
            serde_json::from_str::<Envelope>(&serde_json::to_string(&envelope).unwrap()).unwrap(),
            envelope
        );
    }

    #[test]
    fn capture_into_a_chosen_circle_keeps_the_citation() {
        let circle = CircleId::new();
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        let task = capture_text_in_circle("Synthetic: call Anna", circle, at).unwrap();
        assert_eq!(task.header.circle, circle);
        assert_eq!(task.title.provenance.sources().count(), 1);
        assert!(task.header.area.is_none());
    }

    #[test]
    fn proposed_area_cites_the_capture_and_confirmation_states_the_reason() {
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        let task = capture_text("Synthetic: call Anna", at).unwrap();
        let area = AreaId::new();
        let source = task.title.provenance.sources().next().unwrap().clone();

        let proposed = propose_area(&task, area).unwrap();
        let fact = proposed.header.area.as_ref().unwrap();
        assert_eq!(fact.value, area);
        assert_eq!(fact.assertion, Assertion::Proposed);
        assert_eq!(fact.provenance.sources().next(), Some(&source));
        assert!(Envelope::new(Object::Task(proposed)).is_ok());

        let confirmed = confirm_area(&task, area, "chosen by user").unwrap();
        let fact = confirmed.header.area.as_ref().unwrap();
        assert_eq!(fact.assertion, Assertion::Confirmed);
        assert!(matches!(fact.provenance, Provenance::Unsourced { .. }));
        assert!(Envelope::new(Object::Task(confirmed)).is_ok());
    }

    #[test]
    fn capture_with_source_cites_a_source_that_exists() {
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        let circle = CircleId::new();
        let (source, task) =
            capture_text_with_source("Synthetic: call Anna", circle, at, PrincipalId::new())
                .unwrap();
        assert_eq!(
            task.title.provenance.sources().next().unwrap().source,
            source.id
        );
        assert_eq!(source.circle, circle);
        assert_eq!(source.kind, SourceKind::Text);
        assert!(Envelope::new(Object::Source(source)).is_ok());
    }

    #[test]
    fn voice_capture_cites_a_time_span_of_a_voice_source() {
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        let circle = CircleId::new();
        let (source, task) = capture_voice_in_circle(
            "Synthetic: remind me to call Anna",
            (3000, 7250),
            circle,
            at,
            PrincipalId::new(),
        )
        .unwrap();
        assert_eq!(source.kind, SourceKind::Voice);
        let cited = task.title.provenance.sources().next().unwrap().clone();
        assert_eq!(cited.source, source.id);
        assert_eq!(
            cited.locator,
            Some(Locator::TimeSpan {
                start_ms: 3000,
                end_ms: 7250
            })
        );
        let envelope = Envelope::new(Object::Task(task)).unwrap();
        let found = search_envelopes([Some(&envelope)], "anna");
        assert_eq!(found.matches.len(), 1);
        assert_eq!(found.matches[0].sources[0].locator, cited.locator);
    }

    #[test]
    fn a_confirmed_due_date_cites_the_note() {
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        let (source, task) = capture_voice_in_circle(
            "Synthetic: call the dentist tomorrow at ten",
            (100, 2_400),
            CircleId::new(),
            at,
            PrincipalId::new(),
        )
        .unwrap();
        let due = Timestamp(OffsetDateTime::UNIX_EPOCH + time::Duration::days(1));
        let confirmed = confirm_due(&task, due).unwrap();
        let fact = confirmed.due.as_ref().unwrap();
        assert_eq!(fact.value, due);
        assert_eq!(fact.assertion, Assertion::Confirmed);
        let cited = fact.provenance.sources().next().unwrap();
        assert_eq!(cited.source, source.id);
        assert_eq!(
            cited.locator,
            Some(Locator::TimeSpan {
                start_ms: 100,
                end_ms: 2_400
            })
        );
        assert!(Envelope::new(Object::Task(confirmed.clone())).is_ok());

        let before = Timestamp(due.0 - time::Duration::hours(1));
        assert_eq!(reminder_due(&confirmed, None, before), Ok(due));
        assert_eq!(
            reminder_due(&confirmed, None, due),
            Err(DueError::NotFuture)
        );
        assert_eq!(reminder_due(&task, None, before), Err(DueError::Missing));
        let explicit = Timestamp(due.0 + time::Duration::hours(1));
        assert_eq!(reminder_due(&task, Some(explicit), before), Ok(explicit));
        let mut proposed = confirmed;
        proposed.due.as_mut().unwrap().assertion = Assertion::Proposed;
        assert_eq!(
            reminder_due(&proposed, None, before),
            Err(DueError::NotConfirmed)
        );
    }

    #[test]
    fn voice_capture_refuses_a_canary_and_an_empty_span() {
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        let by = PrincipalId::new();
        let circle = CircleId::new();
        // Shapes a speech-to-text runtime produces for the spoken marker, not only the written one.
        for heard in [
            "CANARY-VOX-1 call",
            "Canary Vox 1, ricordami di chiamare",
            "canary box one remind me",
            "Remind me: canary, vox one",
        ] {
            assert_eq!(
                capture_voice_in_circle(heard, (0, 10), circle, at, by).unwrap_err(),
                CaptureError::CanaryInput,
                "{heard}"
            );
        }
        assert!(
            capture_voice_in_circle("Synthetic: the canaries sing", (0, 10), circle, at, by)
                .is_ok()
        );
        assert_eq!(
            capture_voice_in_circle("Synthetic: call", (10, 10), circle, at, by).unwrap_err(),
            CaptureError::EmptySpan
        );
        assert_eq!(
            capture_voice_in_circle("  ", (0, 10), circle, at, by).unwrap_err(),
            CaptureError::BlankText
        );
    }

    #[test]
    fn confirming_the_proposal_keeps_its_evidence() {
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        let task = capture_text("Synthetic: call Anna", at).unwrap();
        let cited = task.title.provenance.sources().next().unwrap().clone();
        assert_eq!(confirm_proposed(&task), Err(AreaError::NotProposed));

        let proposed = propose_area(&task, AreaId::new()).unwrap();
        let confirmed = confirm_proposed(&proposed).unwrap();
        let fact = confirmed.header.area.as_ref().unwrap();
        assert_eq!(fact.assertion, Assertion::Confirmed);
        assert_eq!(fact.provenance.sources().next(), Some(&cited));
        assert_eq!(confirm_proposed(&confirmed), Err(AreaError::NotProposed));
    }

    #[test]
    fn area_assignment_rejects_a_proposal_without_a_source_and_a_blank_reason() {
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        let task = capture_text("Synthetic: call Anna", at).unwrap();
        let unsourced = Task {
            title: Fact {
                provenance: Provenance::Unsourced {
                    reason: UnsourcedReason::new("typed by user").unwrap(),
                },
                ..task.title.clone()
            },
            ..task.clone()
        };
        assert_eq!(
            propose_area(&unsourced, AreaId::new()),
            Err(AreaError::NoSource)
        );
        assert_eq!(
            confirm_area(&task, AreaId::new(), "  "),
            Err(AreaError::BlankReason)
        );
    }

    #[test]
    fn proposed_action_cites_the_capture_and_is_scoped_to_the_task() {
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        let task = capture_text("Synthetic: call Anna tomorrow", at).unwrap();
        let requester = PrincipalId::new();
        let proposal = propose_action_for_task(
            &task,
            requester,
            draft("create_task", "demo-policy-v1", "demo-idem-v1", at),
        )
        .unwrap();

        assert_eq!(proposal.requester, requester);
        assert_eq!(proposal.target_circle, task.header.circle);
        assert_eq!(proposal.target_resource_refs, vec![task.header.id]);
        assert_eq!(
            proposal.source_refs,
            task.title.provenance.sources().cloned().collect::<Vec<_>>()
        );
        assert_eq!(proposal.approval_requirement, ApprovalRequirement::Required);
        assert_eq!(proposal.risk_class, RiskClass::Low);
        assert_eq!(proposal.reversibility, Reversibility::Cancellable);
        assert_eq!(
            proposal.policy_context_hash,
            PolicyContextHash::new("demo-policy-v1").unwrap()
        );
        assert!(!format!("{:?}", proposal.proposed_payload).contains("tomorrow"));
    }

    #[test]
    fn proposed_action_refuses_a_task_without_a_source() {
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        let task = capture_text("Synthetic: call Anna", at).unwrap();
        let unsourced = Task {
            title: Fact {
                provenance: Provenance::Unsourced {
                    reason: UnsourcedReason::new("typed by user").unwrap(),
                },
                ..task.title.clone()
            },
            ..task
        };
        assert_eq!(
            propose_action_for_task(
                &unsourced,
                PrincipalId::new(),
                draft("create_task", "demo-policy-v1", "demo-idem-v1", at)
            ),
            Err(ActionError::NoSource)
        );
    }

    #[test]
    fn proposed_action_refuses_blank_caller_fields() {
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        let task = capture_text("Synthetic: call Anna", at).unwrap();
        assert!(matches!(
            propose_action_for_task(&task, PrincipalId::new(), draft(" ", "p", "i", at)),
            Err(ActionError::BlankValue(_))
        ));
        assert!(matches!(
            propose_action_for_task(
                &task,
                PrincipalId::new(),
                draft("create_task", " ", "i", at)
            ),
            Err(ActionError::BlankValue(_))
        ));
        assert!(matches!(
            propose_action_for_task(
                &task,
                PrincipalId::new(),
                draft("create_task", "p", " ", at)
            ),
            Err(ActionError::BlankValue(_))
        ));
    }

    #[test]
    fn capture_refuses_blank_and_canary_text() {
        let at = Timestamp(OffsetDateTime::UNIX_EPOCH);
        assert_eq!(capture_text("  \n ", at), Err(CaptureError::BlankText));
        assert_eq!(
            capture_text("CANARY-1-2", at),
            Err(CaptureError::CanaryInput)
        );
    }

    #[test]
    fn capture_locator_counts_characters_not_bytes() {
        let text = "Synthetic: perché è qui";
        let task = capture_text(text, Timestamp(OffsetDateTime::UNIX_EPOCH)).unwrap();
        let refs: Vec<_> = task.title.provenance.sources().collect();
        assert_eq!(
            refs[0].locator,
            Some(Locator::CharSpan {
                start: 0,
                end: u32::try_from(text.chars().count()).unwrap()
            })
        );
        assert!(text.len() > text.chars().count());
    }

    #[test]
    fn search_reports_matches_with_citations_and_counts_refused_lines() {
        let at = Timestamp(OffsetDateTime::from_unix_timestamp(BASE_SECS).unwrap());
        let task = capture_text("Synthetic: call Anna tomorrow", at).unwrap();
        let id = task.header.id.to_string();
        let one = Envelope::new(Object::Task(task)).unwrap();
        let two = Envelope::new(Object::Task(
            capture_text("Synthetic: buy milk", at).unwrap(),
        ))
        .unwrap();
        let inputs = [Some(&one), None, Some(&two)];

        let report = search_envelopes(inputs, "ANNA");
        assert_eq!(report.refused, 1);
        assert_eq!(report.matches.len(), 1);
        assert_eq!(report.matches[0].id, id);
        assert!(report.matches[0].area.is_none());
        assert_eq!(report.matches[0].sources.len(), 1);
        assert!(report.matches[0].sources[0].locator.is_some());
        assert!(report.matches[0].unsourced.is_none());
        assert!(search_envelopes(inputs, "missing").matches.is_empty());
    }

    #[test]
    fn search_reports_the_reason_for_an_unsourced_field() {
        let reason = UnsourcedReason::new("typed by user").unwrap();
        let task = Task {
            header: ObjectHeader {
                id: ObjectId::new(),
                circle: CircleId::new(),
                confidentiality: Confidentiality::Circle,
                server_visibility: ServerVisibility::EndToEndEncrypted,
                area: None,
                provenance: Provenance::Unsourced {
                    reason: reason.clone(),
                },
            },
            title: Fact {
                value: "Synthetic typed note".to_owned(),
                assertion: Assertion::Confirmed,
                provenance: Provenance::Unsourced { reason },
                confidence: None,
            },
            due: None,
            assignees: vec![],
            status: TaskStatus::Open,
        };
        let envelope = Envelope::new(Object::Task(task)).unwrap();

        let report = search_envelopes([Some(&envelope)], "typed");
        assert_eq!(report.refused, 0);
        assert_eq!(report.matches.len(), 1);
        assert!(report.matches[0].sources.is_empty());
        assert_eq!(
            report.matches[0].unsourced.as_deref(),
            Some("typed by user")
        );
    }
}
