//! Core entities, logical schema v0 (WP1).
//!
//! This is a *wire/logical* schema, not a storage decision: there is no revision, clock or
//! merge metadata here because ADR-002/003 are open. Every struct rejects unknown fields and has
//! no `Default`, so nothing can be implied.

use std::num::NonZeroU16;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::{
    id::{AreaId, CircleId, PersonId, PrincipalId, SourceId},
    label::Confidentiality,
    object::ObjectHeader,
    provenance::Fact,
    visibility::ServerVisibility,
};

/// An instant serialised as RFC 3339 (offset kept, so the original wall clock round-trips).
///
/// `ponytail:` fixed offset, not an IANA zone; add the zone with WF-05 (reminders / DST).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(#[serde(with = "time::serde::rfc3339")] pub OffsetDateTime);

/// A circle (M7). Circles may nest via `parent`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Circle {
    /// Stable identity.
    pub id: CircleId,
    /// Human-readable name (non-blank, checked by the envelope).
    pub name: String,
    /// Enclosing circle, if any.
    pub parent: Option<CircleId>,
}

/// An area: *where* an object is filed (work, home, a project…). It is **not** a circle:
/// a circle says *who can see* an object, an area says *where it belongs* (owner decision
/// 2026-11-19). Areas are user-defined, may nest via `parent`, and have no built-in starter
/// set in this crate. One primary area per object is proposed by the model with evidence and
/// confirmed by the user; that assignment lives in
/// [`ObjectHeader::area`](crate::object::ObjectHeader::area).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    /// Stable identity.
    pub id: AreaId,
    /// Human-readable name (non-blank, checked by the envelope).
    pub name: String,
    /// Enclosing area, if any.
    pub parent: Option<AreaId>,
}

/// Role inside a circle. Names are provisional until ADR-005 fixes the taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Role {
    /// Full control of the circle.
    Owner,
    /// Regular participant.
    Member,
    /// Limited, explicitly scoped access.
    Guest,
}

/// A principal's membership in a circle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Membership {
    /// The circle.
    pub circle: CircleId,
    /// The member.
    pub principal: PrincipalId,
    /// Role held.
    pub role: Role,
    /// When the membership started.
    pub since: Timestamp,
}

/// A person in the graph. May be a child or other non-user, hence `principal` is optional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    /// Mandatory object metadata.
    pub header: ObjectHeader,
    /// Display name, with its evidence.
    pub display_name: Fact<String>,
    /// The acting identity of this person, if they have one.
    pub principal: Option<PrincipalId>,
}

/// What kind of input a [`Source`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum SourceKind {
    /// Typed or pasted text.
    Text,
    /// A PDF document.
    Pdf,
    /// A photo or scan.
    Image,
    /// A forwarded email.
    Email,
    /// A voice capture.
    Voice,
}

/// Where facts come from. It is the *origin* of provenance, so it carries its own label and
/// visibility instead of an [`ObjectHeader`] (which would require provenance of provenance).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Stable identity.
    pub id: SourceId,
    /// Owning circle.
    pub circle: CircleId,
    /// Input kind.
    pub kind: SourceKind,
    /// When it was captured.
    pub captured_at: Timestamp,
    /// Who captured it.
    pub captured_by: PrincipalId,
    /// Confidentiality label.
    pub confidentiality: Confidentiality,
    /// What the server side may see.
    pub server_visibility: ServerVisibility,
}

/// Lifecycle of a [`Task`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum TaskStatus {
    /// Still to do.
    Open,
    /// Completed.
    Done,
    /// Abandoned.
    Cancelled,
}

/// The step of a [`Repeat`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatUnit {
    /// Every N days.
    Day,
    /// Every N weeks, on the weekday of the first time.
    Week,
    /// Every N months, on the day of the first time or the last day of a shorter month.
    Month,
    /// Every N years.
    Year,
}

/// How a task comes back once done. The series is counted from `from`, so moving one occurrence, or a short month,
/// never shifts the later ones. The client, which knows the time zone, computes the next occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repeat {
    /// How many units between two occurrences.
    pub every: NonZeroU16,
    /// The unit.
    pub unit: RepeatUnit,
    /// The first occurrence; its wall clock is the time of day of the series.
    pub from: Timestamp,
}

/// Something to do (M2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    /// Mandatory object metadata.
    pub header: ObjectHeader,
    /// What to do.
    pub title: Fact<String>,
    /// Deadline, if any.
    pub due: Option<Fact<Timestamp>>,
    /// Who is responsible.
    pub assignees: Vec<Fact<PersonId>>,
    /// Lifecycle state.
    pub status: TaskStatus,
    /// How it comes back, for a recurring task. Absent from the payload otherwise, which stays as it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Fact<Repeat>>,
    /// Present when it happens at `due` instead of being due by then: a visit, a dinner. The app's appointments are
    /// tasks, so that confirming, sharing, repeating and undoing are written once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appointment: Option<Fact<Appointment>>,
    /// When to remind, in minutes before `due`; none means at `due`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<u32>,
}

/// What an appointment says beyond its start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Appointment {
    /// When it ends, if known; never before it starts (checked by the envelope).
    pub ends_at: Option<Timestamp>,
    /// Everyone in the family sees it. Without assignees, it is everyone's.
    pub family: bool,
}

/// A calendar commitment (M1), as a calendar outside Regìa has it; the app's own are [`Task`]s with an [`Appointment`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    /// Mandatory object metadata.
    pub header: ObjectHeader,
    /// What happens.
    pub title: Fact<String>,
    /// Start instant.
    pub starts_at: Fact<Timestamp>,
    /// End instant; never before `starts_at` (checked by the envelope).
    pub ends_at: Option<Fact<Timestamp>>,
    /// Who takes part.
    pub participants: Vec<Fact<PersonId>>,
}

/// What a date found in a document *means*. Confusing these is a named failure case
/// (report §4.10, §5.1), so the role is part of the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum DateRole {
    /// Date the document was issued.
    Issued,
    /// Deadline stated by the document.
    Due,
    /// Appointment or event date.
    Appointment,
    /// Payment date.
    Payment,
}

/// A date together with its meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatedValue {
    /// What the date means.
    pub role: DateRole,
    /// The instant.
    pub at: Timestamp,
}

/// A document derived from a captured source (M13, M15).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// Mandatory object metadata.
    pub header: ObjectHeader,
    /// Title.
    pub title: Fact<String>,
    /// The captured source it comes from.
    pub source: SourceId,
    /// Dates found in it, each with a role and its own evidence.
    pub dates: Vec<Fact<DatedValue>>,
}
