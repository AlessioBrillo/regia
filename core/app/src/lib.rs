//! MVP-1 application facade (roadmap, 2026-12-10): the only surface the phone app calls.
//!
//! One person, one personal circle, everything on the device. A note is captured with its source (AR-06), the
//! due date is read by `norm-1` + R0 and stored as `Proposed`; only a person's confirmation makes it `Confirmed`,
//! and only a confirmed, future due date yields a reminder (README principles 1 and 2). Every confirmation,
//! cancellation and completion appends a content-free [`AuditEvent`].
//!
//! The domain [`regia_domain::Workflow`] is not used: it forbids a requester approving their own proposal, and here
//! no agent acts on anyone's behalf; a person confirms facts about their own note. ADR-007 stays open.
//!
//! Storage, in the app's private directory: `identity.json` (principal and circle, created on first open),
//! `objects.jsonl` (one [`Envelope`] per line, rewritten atomically) and `audit.jsonl` (append-only).
//! `ponytail:` the whole object file is rewritten on every change, fine for one person's notes; replace it with
//! the store chosen in ADR-002 when DAT-01 closes. An unreadable line stops every write: it is never dropped.

use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub use regia_assist::due::{Due, PIPELINE};
use regia_domain::{
    AuditDecision, AuditEvent, AuditRecord, AuditResult, CircleId, Envelope, Object, ObjectId,
    PolicyVersion, PrincipalId, Task, TaskStatus, Timestamp,
    capture::{
        CaptureError, DueError, capture_text_with_source, confirm_due, propose_due, reminder_due,
    },
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

/// What a person did to a note. The audit records it as the policy version, so every record says which
/// rule, and which operation, produced it, without any content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// A due date was confirmed.
    Confirm,
    /// The note was discarded.
    Cancel,
    /// The note was done.
    Complete,
}

impl Op {
    /// The policy version written in the audit record.
    #[must_use]
    pub const fn policy_version(self) -> &'static str {
        match self {
            Self::Confirm => "mvp1-confirm-1",
            Self::Cancel => "mvp1-cancel-1",
            Self::Complete => "mvp1-complete-1",
        }
    }
}

const IDENTITY: &str = "identity.json";
const OBJECTS: &str = "objects.jsonl";
const AUDIT: &str = "audit.jsonl";
const LOCK: &str = ".lock";

/// Why an operation was refused. Nothing is written when an error is returned, except where noted.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// The device storage failed. The message names the file, never its content.
    #[error("storage: {0}")]
    Storage(String),
    /// A stored line cannot be read. Nothing is written until it is repaired: it is never dropped silently.
    #[error("line {line} of {file} is unreadable; nothing is written until it is repaired")]
    Corrupt {
        /// File name inside the app directory.
        file: &'static str,
        /// 1-based line number.
        line: usize,
    },
    /// The note cannot be captured (blank, or a canary marker).
    #[error(transparent)]
    Capture(#[from] CaptureError),
    /// The due date cannot be confirmed (for example, it is not in the future).
    #[error(transparent)]
    Due(#[from] DueError),
    /// No open note has this id.
    #[error("no open note with this id")]
    NotFound,
}

/// A note as the app shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// Stable id (UUID v7 text).
    pub id: String,
    /// What the person said or typed.
    pub text: String,
    /// Open, done or cancelled.
    pub status: TaskStatus,
    /// Due date, proposed or confirmed.
    pub due: Option<OffsetDateTime>,
    /// Whether a person confirmed `due`. Only confirmed dates are reminded.
    pub due_confirmed: bool,
    /// Stable, positive id for the platform notification of this note.
    pub notification_id: i32,
}

/// What [`App::capture`] returns: the stored note and what the rules read in it, for the person to confirm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captured {
    /// The note, stored with a proposed due date when the rules found a day and a time.
    pub note: Note,
    /// The rules' reading, with the verbatim evidence.
    pub proposal: Due,
    /// Versions of the steps that produced the proposal.
    pub pipeline: &'static str,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Identity {
    principal: PrincipalId,
    circle: CircleId,
}

/// The application state on one device.
#[derive(Debug)]
pub struct App {
    dir: PathBuf,
    me: PrincipalId,
    circle: CircleId,
}

impl App {
    /// Opens the store in `dir`, creating it and the person's identity on first use.
    ///
    /// # Errors
    ///
    /// [`AppError::Storage`] when the directory cannot be used, [`AppError::Corrupt`] when a stored line is
    /// unreadable.
    pub fn open(dir: &Path) -> Result<Self, AppError> {
        fs::create_dir_all(dir).map_err(|e| storage("app directory", &e))?;
        let path = dir.join(IDENTITY);
        let id = match fs::read_to_string(&path) {
            Ok(s) => serde_json::from_str::<Identity>(&s).map_err(|_| AppError::Corrupt {
                file: IDENTITY,
                line: 1,
            })?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                if dir.join(OBJECTS).exists() || dir.join(AUDIT).exists() {
                    return Err(AppError::Storage(
                        "identity.json is missing but notes exist; restore it instead of starting over"
                            .to_owned(),
                    ));
                }
                let id = Identity {
                    principal: PrincipalId::new(),
                    circle: CircleId::new(),
                };
                let json = serde_json::to_string(&id).map_err(|e| storage(IDENTITY, &e))?;
                write_atomic(&path, &json)?;
                id
            }
            Err(e) => return Err(storage(IDENTITY, &e)),
        };
        let app = Self {
            dir: dir.to_owned(),
            me: id.principal,
            circle: id.circle,
        };
        app.load()?;
        app.audit()?;
        Ok(app)
    }

    /// Captures a note and proposes its due date. The note is stored at once, so closing the app before
    /// confirming loses nothing; its due date stays `Proposed` and is not reminded.
    ///
    /// # Errors
    ///
    /// [`AppError::Capture`] for a blank note or a canary marker (nothing is written), or a storage error.
    pub fn capture(&self, text: &str, now: OffsetDateTime) -> Result<Captured, AppError> {
        let (source, task) = capture_text_with_source(text, self.circle, Timestamp(now), self.me)?;
        let proposal = regia_assist::due::propose_due(text, now);
        let task = match &proposal {
            Due::At { at, .. } if *at > now => propose_due(&task, Timestamp(*at))?,
            _ => task,
        };
        let _lock = self.lock()?;
        let mut objects = self.load()?;
        objects.push(envelope(Object::Source(source))?);
        objects.push(envelope(Object::Task(task.clone()))?);
        self.save(&objects)?;
        Ok(Captured {
            note: note(&task),
            proposal,
            pipeline: PIPELINE,
        })
    }

    /// A person confirms `due` for an open note: the date becomes `Confirmed` and the note is reminded at `due`.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`], [`AppError::Due`] when `due` is not after `now`, or a storage error.
    pub fn confirm(
        &self,
        id: &str,
        due: OffsetDateTime,
        now: OffsetDateTime,
    ) -> Result<Note, AppError> {
        self.update(id, now, Op::Confirm, |task| {
            let confirmed = confirm_due(task, Timestamp(due))?;
            reminder_due(&confirmed, None, Timestamp(now))?;
            Ok(confirmed)
        })
    }

    /// A person discards an open note. It stays stored as `Cancelled`; the audit records the person's choice.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] or a storage error.
    pub fn cancel(&self, id: &str, now: OffsetDateTime) -> Result<Note, AppError> {
        self.update(id, now, Op::Cancel, |task| {
            Ok(with_status(task, TaskStatus::Cancelled))
        })
    }

    /// A person marks an open note as done; its reminder is no longer listed.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] or a storage error.
    pub fn complete(&self, id: &str, now: OffsetDateTime) -> Result<Note, AppError> {
        self.update(id, now, Op::Complete, |task| {
            Ok(with_status(task, TaskStatus::Done))
        })
    }

    /// Open notes, the soonest due first, notes without a date last.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn notes(&self) -> Result<Vec<Note>, AppError> {
        let mut notes: Vec<Note> = self
            .load()?
            .iter()
            .filter_map(|e| match e.object() {
                Object::Task(t) if t.status == TaskStatus::Open => Some(note(t)),
                _ => None,
            })
            .collect();
        notes.sort_by_key(|n| (n.due.is_none(), n.due));
        Ok(notes)
    }

    /// Open notes with a confirmed due date after `now`: what the platform must have scheduled. The app
    /// reschedules from this list on every start, so reminders survive a reboot or a reinstall of the alarms.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn reminders(&self, now: OffsetDateTime) -> Result<Vec<Note>, AppError> {
        Ok(self
            .notes()?
            .into_iter()
            .filter(|n| n.due_confirmed && n.due.is_some_and(|d| d > now))
            .collect())
    }

    /// The content-free audit trail, oldest first.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn audit(&self) -> Result<Vec<AuditEvent>, AppError> {
        read_jsonl(&self.dir.join(AUDIT), AUDIT)
    }

    /// One writer at a time per directory, across isolates and processes (std advisory lock).
    fn lock(&self) -> Result<fs::File, AppError> {
        let file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.dir.join(LOCK))
            .map_err(|e| storage(LOCK, &e))?;
        file.lock().map_err(|e| storage(LOCK, &e))?;
        Ok(file)
    }

    fn update(
        &self,
        id: &str,
        now: OffsetDateTime,
        op: Op,
        change: impl FnOnce(&Task) -> Result<Task, AppError>,
    ) -> Result<Note, AppError> {
        let id: ObjectId = id.parse().map_err(|_| AppError::NotFound)?;
        let _lock = self.lock()?;
        let mut objects = self.load()?;
        let (i, task) = objects
            .iter()
            .enumerate()
            .find_map(|(i, e)| match e.object() {
                Object::Task(t) if t.status == TaskStatus::Open && t.header.id == id => {
                    Some((i, t))
                }
                _ => None,
            })
            .ok_or(AppError::NotFound)?;
        let updated = change(task)?;
        objects[i] = envelope(Object::Task(updated.clone()))?;
        let line = self.audit_line(&updated, now, op)?;
        // The record goes first: a change never lands without its record. ponytail: if the save below fails,
        // the audit holds a record of a change that did not land and a retry adds another; write both in one
        // transaction when the ADR-002 store exists.
        self.append_audit(&line)?;
        self.save(&objects)?;
        Ok(note(&updated))
    }

    fn audit_line(&self, task: &Task, now: OffsetDateTime, op: Op) -> Result<String, AppError> {
        let event = AuditEvent::new(AuditRecord {
            at: Timestamp(now),
            actor: self.me,
            action: task.header.id,
            target_circle: self.circle,
            decision: AuditDecision::Allow,
            approver: Some(self.me),
            policy_version: PolicyVersion::new(op.policy_version())
                .map_err(|e| AppError::Storage(e.to_string()))?,
            result: AuditResult::Succeeded,
            source_refs: task.title.provenance.sources().cloned().collect(),
        })
        .map_err(|e| AppError::Storage(e.to_string()))?;
        serde_json::to_string(&event).map_err(|e| storage(AUDIT, &e))
    }

    fn append_audit(&self, line: &str) -> Result<(), AppError> {
        // A torn last line (a crash mid-append) must stop writes, not swallow the next record.
        self.audit()?;
        let path = self.dir.join(AUDIT);
        if fs::read(&path).is_ok_and(|b| b.last().is_some_and(|&c| c != b'\n')) {
            return Err(AppError::Corrupt {
                file: AUDIT,
                line: 0,
            });
        }
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| storage(AUDIT, &e))?;
        writeln!(file, "{line}").map_err(|e| storage(AUDIT, &e))?;
        file.sync_all().map_err(|e| storage(AUDIT, &e))
    }

    fn load(&self) -> Result<Vec<Envelope>, AppError> {
        read_jsonl(&self.dir.join(OBJECTS), OBJECTS)
    }

    fn save(&self, objects: &[Envelope]) -> Result<(), AppError> {
        let mut text = String::new();
        for e in objects {
            text.push_str(&serde_json::to_string(e).map_err(|e| storage(OBJECTS, &e))?);
            text.push('\n');
        }
        write_atomic(&self.dir.join(OBJECTS), &text)
    }
}

fn read_jsonl<T: serde::de::DeserializeOwned>(
    path: &Path,
    file: &'static str,
) -> Result<Vec<T>, AppError> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(storage(file, &e)),
    };
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| serde_json::from_str(l).map_err(|_| AppError::Corrupt { file, line: i + 1 }))
        .collect()
}

/// Temp file, sync, rename: a crash leaves the old file or the new one, never half of one.
fn write_atomic(path: &Path, text: &str) -> Result<(), AppError> {
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let temp = path.with_extension("tmp");
    let mut file = fs::File::create(&temp).map_err(|e| storage(&name, &e))?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|e| storage(&name, &e))?;
    drop(file);
    fs::rename(&temp, path).map_err(|e| storage(&name, &e))?;
    // The rename itself must survive a power loss (POSIX: sync the directory entry).
    #[cfg(unix)]
    if let Some(dir) = path.parent() {
        fs::File::open(dir)
            .and_then(|d| d.sync_all())
            .map_err(|e| storage(&name, &e))?;
    }
    Ok(())
}

fn storage(what: &str, e: &dyn std::fmt::Display) -> AppError {
    AppError::Storage(format!("{what}: {e}"))
}

fn envelope(object: Object) -> Result<Envelope, AppError> {
    Envelope::new(object).map_err(|e| AppError::Storage(e.to_string()))
}

fn with_status(task: &Task, status: TaskStatus) -> Task {
    let mut t = task.clone();
    t.status = status;
    t
}

fn note(t: &Task) -> Note {
    Note {
        id: t.header.id.to_string(),
        text: t.title.value.clone(),
        status: t.status,
        due: t.due.as_ref().map(|f| f.value.0),
        due_confirmed: t
            .due
            .as_ref()
            .is_some_and(|f| f.assertion == regia_domain::Assertion::Confirmed),
        notification_id: notification_id(t.header.id),
    }
}

/// The last 31 bits of the id: UUID v7 ends in random bits, so ids of one person's notes do not collide in practice.
fn notification_id(id: ObjectId) -> i32 {
    let b = Uuid::from(id).into_bytes();
    i32::from_be_bytes([b[12] & 0x7f, b[13], b[14], b[15]]).max(1)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use time::{Duration, UtcOffset};

    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("regia-app-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    /// A winter evening in Italy (+01:00).
    fn now() -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(1_765_350_000)
            .unwrap()
            .to_offset(UtcOffset::from_hms(1, 0, 0).unwrap())
    }

    #[test]
    fn a_dictated_note_becomes_a_reminder_only_after_confirmation_and_survives_a_restart() {
        let d = dir("flow");
        let app = App::open(&d).unwrap();
        let c = app
            .capture("Ricordami di chiamare il dentista domani alle dieci", now())
            .unwrap();
        let Due::At { at, evidence } = &c.proposal else {
            panic!("{:?}", c.proposal)
        };
        assert!(evidence.contains("domani"));
        assert_eq!(c.note.due, Some(*at));
        assert!(!c.note.due_confirmed);
        assert!(
            app.reminders(now()).unwrap().is_empty(),
            "proposed is not reminded"
        );

        let confirmed = app.confirm(&c.note.id, *at, now()).unwrap();
        assert!(confirmed.due_confirmed);
        assert!(confirmed.notification_id > 0);

        let reopened = App::open(&d).unwrap();
        assert_eq!(reopened.me, app.me);
        assert_eq!(reopened.reminders(now()).unwrap(), vec![confirmed.clone()]);
        let audit = reopened.audit().unwrap();
        assert_eq!(audit.len(), 1);
        let json = serde_json::to_string(&audit[0]).unwrap();
        assert!(!json.contains("dentista"), "audit is content-free: {json}");

        reopened.complete(&c.note.id, now()).unwrap();
        assert!(reopened.notes().unwrap().is_empty());
        assert!(reopened.reminders(now()).unwrap().is_empty());
        assert!(matches!(
            reopened.complete(&c.note.id, now()),
            Err(AppError::NotFound)
        ));
        let ops: Vec<String> = reopened
            .audit()
            .unwrap()
            .iter()
            .map(|e| e.policy_version().as_str().to_owned())
            .collect();
        assert_eq!(
            ops,
            [Op::Confirm.policy_version(), Op::Complete.policy_version()]
        );
    }

    #[test]
    fn ids_are_compared_as_uuids() {
        let app = App::open(&dir("upper")).unwrap();
        let c = app.capture("Comprare latte", now()).unwrap();
        app.complete(&c.note.id.to_uppercase(), now()).unwrap();
        assert!(app.notes().unwrap().is_empty());
        assert!(matches!(
            app.complete("not-an-id", now()),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn a_torn_audit_line_stops_writes_and_changes_nothing() {
        let d = dir("torn");
        let app = App::open(&d).unwrap();
        let c = app.capture("Comprare latte", now()).unwrap();
        let path = d.join(AUDIT);
        fs::write(&path, "{\"id\":").unwrap();
        assert!(matches!(
            app.complete(&c.note.id, now()),
            Err(AppError::Corrupt { file: AUDIT, .. })
        ));
        assert_eq!(app.notes().unwrap().len(), 1, "the change did not land");
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"id\":");
    }

    #[test]
    fn a_lost_identity_is_not_silently_replaced() {
        let d = dir("identity");
        App::open(&d)
            .unwrap()
            .capture("Comprare latte", now())
            .unwrap();
        fs::remove_file(d.join(IDENTITY)).unwrap();
        assert!(matches!(App::open(&d), Err(AppError::Storage(_))));
        assert!(!d.join(IDENTITY).exists());
    }

    #[test]
    fn a_day_without_time_is_proposed_but_not_stored_as_a_due_date() {
        let app = App::open(&dir("day")).unwrap();
        let c = app.capture("Chiamare l'idraulico domani", now()).unwrap();
        assert!(matches!(c.proposal, Due::Day { .. }));
        assert_eq!(c.note.due, None);
        let at = now() + Duration::days(1);
        assert!(app.confirm(&c.note.id, at, now()).unwrap().due_confirmed);
    }

    #[test]
    fn refusals_write_nothing() {
        let d = dir("refuse");
        let app = App::open(&d).unwrap();
        assert!(matches!(
            app.capture("CANARY-1-2 call", now()),
            Err(AppError::Capture(CaptureError::CanaryInput))
        ));
        assert!(matches!(
            app.capture("   ", now()),
            Err(AppError::Capture(CaptureError::BlankText))
        ));
        assert!(app.notes().unwrap().is_empty());

        let c = app.capture("Comprare latte pane e uova", now()).unwrap();
        assert_eq!(c.proposal, Due::Nothing);
        assert!(matches!(
            app.confirm(&c.note.id, now() - Duration::hours(1), now()),
            Err(AppError::Due(DueError::NotFuture))
        ));
        assert!(!app.notes().unwrap()[0].due_confirmed);
        assert!(app.audit().unwrap().is_empty());

        app.cancel(&c.note.id, now()).unwrap();
        assert!(app.notes().unwrap().is_empty());
        assert_eq!(
            app.audit().unwrap()[0].policy_version().as_str(),
            Op::Cancel.policy_version()
        );
    }

    #[test]
    fn an_unreadable_line_stops_every_write_and_is_kept() {
        let d = dir("corrupt");
        let app = App::open(&d).unwrap();
        app.capture("Comprare latte", now()).unwrap();
        let path = d.join(OBJECTS);
        let mut text = fs::read_to_string(&path).unwrap();
        text.push_str("{not json\n");
        fs::write(&path, &text).unwrap();
        assert!(matches!(
            App::open(&d),
            Err(AppError::Corrupt { line: 3, .. })
        ));
        assert!(matches!(
            app.capture("Comprare pane", now()),
            Err(AppError::Corrupt { .. })
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }
}
