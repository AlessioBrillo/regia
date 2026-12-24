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
//! MVP-2 adds shopping lists (owner decision 2026-12-11): items are tasks in a person-confirmed "Spesa" area, a
//! purchase is a `Bought` audit record, and `habit-1` proposes putting an item back; nothing is added unasked.
//!
//! Storage, in the app's private directory: `identity.json` (principal and circle, created on first open),
//! `objects.jsonl` (one [`Envelope`] per line, rewritten atomically) and `audit.jsonl` (append-only).
//! `ponytail:` the whole object file is rewritten on every change, fine for one person's notes; replace it with
//! the store chosen in ADR-002 when DAT-01 closes. An unreadable line stops every write: it is never dropped.

mod backup;
mod family;

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub use backup::{BackupError, BackupStatus};
use family::kind_of;
pub use family::{Added, Closed, FamilyMember, FamilyStatus, Joiner, SyncReport};
pub use regia_assist::{
    due::{Chosen, Due, PIPELINE, Repeats},
    list::Items,
};
use regia_assist::{habit, list::item_key};
use regia_domain::{
    Area, AreaId, Assertion, AuditDecision, AuditEvent, AuditRecord, AuditResult, CircleId,
    Envelope, Fact, Object, ObjectId, PolicyVersion, PrincipalId, Provenance, Task, TaskStatus,
    UnsourcedReason,
    capture::{
        CaptureError, DueError, capture_text_with_source, confirm_area, confirm_due, has_canary,
        propose_due, reminder_due,
    },
};
pub use regia_domain::{Repeat, RepeatUnit, Timestamp};
pub use regia_share::ShareError;
use regia_share::ShareEventKind;
use serde::{Deserialize, Serialize};
use time::{Date, Duration, OffsetDateTime};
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
    /// A shopping item was bought.
    Bought,
    /// A note became shopping items.
    File,
    /// Shopping items were typed into the list.
    Add,
    /// A proposed item was put back on the list.
    Accept,
    /// A proposed item was not wanted now.
    Skip,
    /// A closed note or item was opened again: the person undid the choice.
    Reopen,
    /// The words of a note were corrected.
    Edit,
    /// A person chose how a note repeats, or that it no longer does.
    Repeat,
}

impl Op {
    /// The policy version written in the audit record.
    #[must_use]
    pub const fn policy_version(self) -> &'static str {
        match self {
            Self::Confirm => "mvp1-confirm-1",
            Self::Cancel => "mvp1-cancel-1",
            Self::Complete => "mvp1-complete-1",
            Self::Bought => "mvp2-bought-1",
            Self::File => "mvp2-file-1",
            Self::Add => "mvp2-add-1",
            Self::Accept => "mvp2-accept-1",
            Self::Skip => "mvp2-skip-1",
            Self::Reopen => "mvp7-reopen-1",
            Self::Edit => "mvp7-edit-1",
            Self::Repeat => "mvp8-repeat-1",
        }
    }
}

const IDENTITY: &str = "identity.json";
const OBJECTS: &str = "objects.jsonl";
const AUDIT: &str = "audit.jsonl";
const LOCK: &str = ".lock";
/// The one area MVP-2 uses: where shopping items are filed (owner decision 2026-12-11).
const SPESA: &str = "Spesa";
/// How many done notes [`App::done`] returns.
const DONE_SHOWN: usize = 50;
/// Purchases cited as evidence when an item is proposed again.
const EVIDENCE_TRIPS: usize = 5;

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
    /// The family circle refused or could not be reached.
    #[error(transparent)]
    Family(ShareError),
    /// The backup cannot be made or restored.
    #[error(transparent)]
    Backup(#[from] BackupError),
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
    /// The family member who has to do it, when it is assigned.
    pub assigned_to: Option<String>,
    /// Whether this phone's person has to do it: true for anything not assigned.
    pub mine: bool,
    /// How it comes back once done.
    pub repeat: Option<Repeat>,
}

/// What [`App::capture`] returns: the stored note and what the rules read in it, for the person to confirm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captured {
    /// The note, stored with a proposed due date when the rules found a day and a time.
    pub note: Note,
    /// The rules' reading, with the verbatim evidence. For a note that repeats, its first time.
    pub proposal: Due,
    /// How the note repeats, when the rules can say it.
    pub repeat: Option<Repeats>,
    /// Versions of the steps that produced the proposal.
    pub pipeline: &'static str,
    /// What the rules read as a shopping list, for the person to confirm and edit.
    pub items: Option<Items>,
}

/// An item the person usually buys again, proposed for the list. Never added without a choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    /// What identifies the item across purchases; pass it back to accept or skip.
    pub key: String,
    /// The item as last bought.
    pub text: String,
    /// Usual interval in days.
    pub every_days: u32,
    /// Day of the last purchase.
    pub last: Date,
    /// Trips the interval was read from.
    pub trips: usize,
    /// The day it was due.
    pub due_on: Date,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Identity {
    principal: PrincipalId,
    circle: CircleId,
}

/// The application state on one device. A clone is the same store: every write takes the store's file lock.
#[derive(Debug, Clone)]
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
        let mut repeat = regia_assist::due::propose_repeat(text, now);
        let proposal = match &mut repeat {
            Some(r) => std::mem::replace(&mut r.first, Due::Nothing),
            None => regia_assist::due::propose_due(text, now),
        };
        let task = match &proposal {
            // The stored date of a note that repeats would say nothing of the repetition: it waits for the person.
            Due::At { at, .. } if *at > now && repeat.is_none() => {
                propose_due(&task, Timestamp(*at))?
            }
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
            repeat,
            pipeline: PIPELINE,
            items: regia_assist::list::propose_items(text),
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
        self.complete_until(id, None, now)
    }

    /// Like [`App::complete`], but a note that repeats stays open and is due again at `next`, which the caller
    /// computes from its [`Repeat`] because only the phone knows its time zone. `next` is ignored for the others.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`], [`AppError::Due`] when `next` is not after `now`, or a storage error.
    pub fn complete_until(
        &self,
        id: &str,
        next: Option<OffsetDateTime>,
        now: OffsetDateTime,
    ) -> Result<Note, AppError> {
        self.update(id, now, Op::Complete, |task| match next {
            Some(next) if task.repeat.is_some() => {
                let again = confirm_due(task, Timestamp(next))?;
                reminder_due(&again, None, Timestamp(now))?;
                Ok(again)
            }
            _ => Ok(with_status(task, TaskStatus::Done)),
        })
    }

    /// A person chooses how an open note with a confirmed date repeats, or None to stop it.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`], [`AppError::Due`] when no date is confirmed, or a storage error.
    pub fn repeat(
        &self,
        id: &str,
        repeat: Option<Repeat>,
        now: OffsetDateTime,
    ) -> Result<Note, AppError> {
        self.update(id, now, Op::Repeat, |task| {
            let due = task.due.as_ref().ok_or(DueError::Missing)?;
            if due.assertion != Assertion::Confirmed {
                return Err(DueError::NotConfirmed.into());
            }
            let mut t = task.clone();
            t.repeat = repeat.map(chosen).transpose()?;
            Ok(t)
        })
    }

    /// A person undoes a choice: a done, bought or discarded note or item is open again, with its date and assignee.
    /// A note that repeats never closed when it was done: it goes back to `previous`, the date it had, past or not.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] when it is not closed, or a storage error.
    pub fn reopen(
        &self,
        id: &str,
        previous: Option<OffsetDateTime>,
        now: OffsetDateTime,
    ) -> Result<Note, AppError> {
        self.update(id, now, Op::Reopen, |task| {
            if task.status != TaskStatus::Open {
                return Ok(with_status(task, TaskStatus::Open));
            }
            let previous = previous.ok_or(AppError::NotFound)?;
            Ok(confirm_due(task, Timestamp(previous))?)
        })
    }

    /// A person corrects the words of an open note. Date and assignee stay, and it still cites what was said first.
    ///
    /// # Errors
    ///
    /// [`AppError::Capture`] for blank words or a canary marker, [`AppError::NotFound`] (shopping items included), or
    /// a storage error.
    pub fn edit(&self, id: &str, text: &str, now: OffsetDateTime) -> Result<Note, AppError> {
        let text = usable(&[text.to_owned()])?.remove(0);
        self.update(id, now, Op::Edit, |task| {
            if task.header.area.is_some() {
                return Err(AppError::NotFound);
            }
            let mut t = task.clone();
            t.title.value.clone_from(&text);
            t.title.assertion = Assertion::Confirmed;
            Ok(t)
        })
    }

    /// The last notes done, newest first, each with when it was done.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn done(&self) -> Result<Vec<(Note, OffsetDateTime)>, AppError> {
        // A sync in another thread may be appending to the audit.
        let _lock = self.lock()?;
        let objects = self.load()?;
        let spesa = spesa_area(&objects);
        // Later records overwrite earlier ones: a note done twice counts from the last time.
        let when: HashMap<ObjectId, OffsetDateTime> = self
            .audit()?
            .iter()
            .filter(|a| a.policy_version().as_str() == Op::Complete.policy_version())
            .map(|a| (*a.action(), a.at().0))
            .collect();
        let mut done: Vec<(&Task, OffsetDateTime)> = objects
            .iter()
            .filter_map(|e| match e.object() {
                Object::Task(t) if t.status == TaskStatus::Done && !is_item(t, spesa) => {
                    Some((t, *when.get(&t.header.id)?))
                }
                _ => None,
            })
            .collect();
        done.sort_by_key(|(_, at)| std::cmp::Reverse(*at));
        done.truncate(DONE_SHOWN);
        let mut notes: Vec<Note> = done.iter().map(|(t, _)| note(t)).collect();
        self.label(&objects, &mut notes)?;
        Ok(notes
            .into_iter()
            .zip(done.iter().map(|(_, at)| *at))
            .collect())
    }

    /// Open notes, the soonest due first, notes without a date last.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn notes(&self) -> Result<Vec<Note>, AppError> {
        let objects = self.load()?;
        let spesa = spesa_area(&objects);
        let mut notes: Vec<Note> = objects
            .iter()
            .filter_map(|e| match e.object() {
                Object::Task(t) if t.status == TaskStatus::Open && !is_item(t, spesa) => {
                    Some(note(t))
                }
                _ => None,
            })
            .collect();
        notes.sort_by_key(|n| (n.due.is_none(), n.due));
        self.label(&objects, &mut notes)?;
        Ok(notes)
    }

    /// Open notes with a confirmed due date after `now` or in the day before it, and those that repeat even when
    /// late, because their next times are still to come: what the platform must have scheduled. The app reschedules
    /// from this list on every start, so reminders survive a reboot or a reinstall of the alarms. The last day is
    /// there because the platform may deliver late: a reminder still on its way must not be taken for a stale one.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn reminders(&self, now: OffsetDateTime) -> Result<Vec<Note>, AppError> {
        Ok(self
            .notes()?
            .into_iter()
            .filter(|n| {
                n.mine
                    && n.due_confirmed
                    && (n.repeat.is_some() || n.due.is_some_and(|d| d > now - Duration::days(1)))
            })
            .collect())
    }

    /// Open shopping items, in the order they were added.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn list(&self) -> Result<Vec<Note>, AppError> {
        let objects = self.load()?;
        let spesa = spesa_area(&objects);
        // Two phones can add "latte" while apart: one row, and buying it closes both.
        let mut seen = HashSet::new();
        Ok(objects
            .iter()
            .filter_map(|e| match e.object() {
                Object::Task(t) if t.status == TaskStatus::Open && is_item(t, spesa) => {
                    seen.insert(item_key(&t.title.value)).then(|| note(t))
                }
                _ => None,
            })
            .collect())
    }

    /// A person confirms that an open note is a shopping list: each item becomes an open item in "Spesa", citing the
    /// note's source, and the note is discarded. Items already on the list are not added twice.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`]; [`AppError::Capture`] when no item is usable or one carries a canary marker (nothing
    /// is written); or a storage error.
    pub fn file_to_list(
        &self,
        id: &str,
        items: &[String],
        now: OffsetDateTime,
    ) -> Result<Vec<Note>, AppError> {
        let items = usable(items)?;
        let id: ObjectId = id.parse().map_err(|_| AppError::NotFound)?;
        let _lock = self.lock()?;
        let mut objects = self.load()?;
        let (i, base) = objects
            .iter()
            .enumerate()
            .find_map(|(i, e)| match e.object() {
                Object::Task(t) if t.status == TaskStatus::Open && t.header.id == id => {
                    Some((i, t.clone()))
                }
                _ => None,
            })
            .ok_or(AppError::NotFound)?;
        let area = Self::area_in(&mut objects)?;
        let mut added = Vec::new();
        let mut created = Vec::new();
        for text in items {
            if !on_list(&objects, &text) {
                let item = new_item(&base, &text, area)?;
                added.push(note(&item));
                objects.push(envelope(Object::Task(item.clone()))?);
                created.push(item);
            }
        }
        objects[i] = envelope(Object::Task(with_status(&base, TaskStatus::Cancelled)))?;
        self.append_audit(&self.audit_line(&base, now, Op::File)?)?;
        self.save(&objects)?;
        for item in &created {
            self.share(&objects, item, Some(ShareEventKind::Added), now)?;
        }
        Ok(added)
    }

    /// A person types items straight into the list; each is stored with its own source (AR-06).
    ///
    /// # Errors
    ///
    /// [`AppError::Capture`] when no item is usable or one carries a canary marker (nothing is written), or a
    /// storage error.
    pub fn add_items(&self, items: &[String], now: OffsetDateTime) -> Result<Vec<Note>, AppError> {
        let items = usable(items)?;
        let _lock = self.lock()?;
        let mut objects = self.load()?;
        let area = Self::area_in(&mut objects)?;
        let mut added = Vec::new();
        let mut created = Vec::new();
        for text in items {
            if on_list(&objects, &text) {
                continue;
            }
            let (source, task) =
                capture_text_with_source(&text, self.circle, Timestamp(now), self.me)?;
            let item = new_item(&task, &text, area)?;
            added.push(note(&item));
            created.push(item.clone());
            objects.push(envelope(Object::Source(source))?);
            objects.push(envelope(Object::Task(item))?);
        }
        if let Some(first) = created.first() {
            self.append_audit(&self.audit_line(first, now, Op::Add)?)?;
            self.save(&objects)?;
            for item in &created {
                self.share(&objects, item, Some(ShareEventKind::Added), now)?;
            }
        }
        Ok(added)
    }

    /// A person bought a shopping item: it leaves the list and the purchase is recorded for the habit rules.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] or a storage error.
    pub fn bought(&self, id: &str, now: OffsetDateTime) -> Result<Note, AppError> {
        self.update(id, now, Op::Bought, |task| {
            if task.header.area.is_none() {
                return Err(AppError::NotFound);
            }
            Ok(with_status(task, TaskStatus::Done))
        })
    }

    /// Items usually bought again and due today or earlier, and not on the list now. A proposal, never a reminder.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn suggestions(&self, now: OffsetDateTime) -> Result<Vec<Suggestion>, AppError> {
        // A sync in another thread may be appending to the audit.
        let _lock = self.lock()?;
        Ok(suggestions_in(&self.load()?, &self.audit()?, now.date())
            .into_iter()
            .map(|(s, _)| s)
            .collect())
    }

    /// The first day an item will be proposed (today when one is due already), for the app to schedule its nudge.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn next_suggestion(&self, now: OffsetDateTime) -> Result<Option<Date>, AppError> {
        let _lock = self.lock()?;
        Ok(suggestions_in(&self.load()?, &self.audit()?, Date::MAX)
            .first()
            .map(|(s, _)| s.due_on.max(now.date())))
    }

    /// A person puts a proposed item back on the list. The new item cites the earlier purchases.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] when `key` is no longer proposed, or a storage error.
    pub fn accept_suggestion(&self, key: &str, now: OffsetDateTime) -> Result<Note, AppError> {
        let _lock = self.lock()?;
        let mut objects = self.load()?;
        let (_, bought) = suggestions_in(&objects, &self.audit()?, now.date())
            .into_iter()
            .find(|(s, _)| s.key == key)
            .ok_or(AppError::NotFound)?;
        let mut item = bought[0].clone();
        item.header.id = ObjectId::new();
        item.status = TaskStatus::Open;
        let mut refs: Vec<_> = bought
            .iter()
            .flat_map(|t| t.title.provenance.sources().cloned())
            .take(EVIDENCE_TRIPS)
            .collect();
        let first = refs.remove(0);
        item.title.provenance = Provenance::Sourced { first, more: refs };
        item.header.provenance = item.title.provenance.clone();
        self.append_audit(&self.audit_line(&item, now, Op::Accept)?)?;
        let n = note(&item);
        objects.push(envelope(Object::Task(item.clone()))?);
        self.save(&objects)?;
        self.share(&objects, &item, Some(ShareEventKind::Added), now)?;
        Ok(n)
    }

    /// A person does not want a proposed item now: the next proposal is one usual interval after today.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] when `key` is no longer proposed, or a storage error.
    pub fn skip_suggestion(&self, key: &str, now: OffsetDateTime) -> Result<(), AppError> {
        let _lock = self.lock()?;
        let objects = self.load()?;
        let (_, bought) = suggestions_in(&objects, &self.audit()?, now.date())
            .into_iter()
            .find(|(s, _)| s.key == key)
            .ok_or(AppError::NotFound)?;
        self.append_audit(&self.audit_line(&bought[0], now, Op::Skip)?)?;
        self.share(&objects, &bought[0], Some(ShareEventKind::Skipped), now)
    }

    /// The "Spesa" area, created on first use inside the caller's write.
    fn area_in(objects: &mut Vec<Envelope>) -> Result<AreaId, AppError> {
        if let Some(a) = spesa_area(objects) {
            return Ok(a);
        }
        let id = AreaId::new();
        objects.push(envelope(Object::Area(Area {
            id,
            name: SPESA.to_owned(),
            parent: None,
        }))?);
        Ok(id)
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

    /// Applies `change` to the open task `id` (for [`Op::Reopen`], the closed or repeating one) and, for a shopping item, to every other open item of the same name.
    fn update(
        &self,
        id: &str,
        now: OffsetDateTime,
        op: Op,
        change: impl Fn(&Task) -> Result<Task, AppError>,
    ) -> Result<Note, AppError> {
        let id: ObjectId = id.parse().map_err(|_| AppError::NotFound)?;
        let _lock = self.lock()?;
        let mut objects = self.load()?;
        let spesa = spesa_area(&objects);
        let undo = op == Op::Reopen;
        let open: Vec<(usize, &Task)> = objects
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match e.object() {
                Object::Task(t)
                    if (t.status == TaskStatus::Open) != undo || undo && t.repeat.is_some() =>
                {
                    Some((i, t))
                }
                _ => None,
            })
            .collect();
        let task = open
            .iter()
            .find(|(_, t)| t.header.id == id)
            .ok_or(AppError::NotFound)?
            .1;
        // Undoing one purchase must not bring back every earlier one of the same name.
        let same = (is_item(task, spesa) && !undo).then(|| item_key(&task.title.value));
        let mut targets: Vec<(usize, Task)> = vec![];
        for (i, t) in &open {
            let twin = same
                .as_ref()
                .is_some_and(|k| is_item(t, spesa) && item_key(&t.title.value) == *k);
            if t.header.id == id || twin {
                targets.push((*i, change(t)?));
            }
        }
        // The one asked for first: it is the note returned, and the purchase recorded once.
        targets.sort_by_key(|(_, t)| t.header.id != id);
        for (i, updated) in &targets {
            objects[*i] = envelope(Object::Task(updated.clone()))?;
        }
        let updated = targets[0].1.clone();
        let line = self.audit_line(&updated, now, op)?;
        // The record goes first: a change never lands without its record. ponytail: if the save below fails,
        // the audit holds a record of a change that did not land and a retry adds another; write both in one
        // transaction when the ADR-002 store exists.
        self.append_audit(&line)?;
        for (_, twin) in &targets[1..] {
            self.append_audit(&self.audit_line(twin, now, Op::Cancel)?)?;
        }
        self.save(&objects)?;
        for (_, task) in &targets {
            // Twins are closed for the others without a second purchase.
            let kind = if task.header.id == id {
                kind_of(op)
            } else {
                Some(ShareEventKind::Cancelled)
            };
            self.share(&objects, task, kind, now)?;
        }
        let mut notes = [note(&updated)];
        self.label(&objects, &mut notes)?;
        let [n] = notes;
        Ok(n)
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
    match fs::read_to_string(path) {
        Ok(text) => parse_jsonl(&text, file),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(storage(file, &e)),
    }
}

fn parse_jsonl<T: serde::de::DeserializeOwned>(
    text: &str,
    file: &'static str,
) -> Result<Vec<T>, AppError> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| serde_json::from_str(l).map_err(|_| AppError::Corrupt { file, line: i + 1 }))
        .collect()
}

/// Temp file, sync, rename: a crash leaves the old file or the new one, never half of one.
fn write_atomic(path: &Path, text: impl AsRef<[u8]>) -> Result<(), AppError> {
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let temp = path.with_extension("tmp");
    let mut file = fs::File::create(&temp).map_err(|e| storage(&name, &e))?;
    file.write_all(text.as_ref())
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

/// A value the person picked in the app, not read from the note.
fn chosen<T>(value: T) -> Result<Fact<T>, AppError> {
    let reason = UnsourcedReason::new("chosen by the person in the app")
        .map_err(|e| AppError::Storage(e.to_string()))?;
    Ok(Fact {
        value,
        assertion: Assertion::Confirmed,
        provenance: Provenance::Unsourced { reason },
        confidence: None,
    })
}

fn spesa_area(objects: &[Envelope]) -> Option<AreaId> {
    objects.iter().find_map(|e| match e.object() {
        Object::Area(a) if a.name == SPESA => Some(a.id),
        _ => None,
    })
}

fn is_item(t: &Task, spesa: Option<AreaId>) -> bool {
    spesa.is_some() && t.header.area.as_ref().map(|a| a.value) == spesa
}

/// One part of a sentence that says several things, and the other member it names, if exactly one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitPart {
    /// Verbatim stretch of the input; capture it on its own to review it.
    pub text: String,
    /// The member named in it: person id, name and the words as written. Never set for a shopping list.
    pub assignee: Option<(String, String, String)>,
}

impl App {
    /// Reads a sentence as one or more parts (`parts-2`), nothing stored. Each part goes through [`App::capture`]
    /// like a note typed on its own, so every one is confirmed by the person.
    ///
    /// # Errors
    ///
    /// [`AppError::Capture`] for a blank note or a canary marker, before anything is split or written.
    pub fn split_note(&self, text: &str, now: OffsetDateTime) -> Result<Vec<SplitPart>, AppError> {
        if text.trim().is_empty() {
            return Err(CaptureError::BlankText.into());
        }
        if has_canary(text) {
            return Err(CaptureError::CanaryInput.into());
        }
        let members: Vec<FamilyMember> = self
            .family()?
            .map(|f| f.members.into_iter().filter(|m| !m.me).collect())
            .unwrap_or_default();
        let names: Vec<String> = members.iter().map(|m| m.name.clone()).collect();
        Ok(regia_assist::parts::split_parts(text, &names, now)
            .into_iter()
            .map(|p| SplitPart {
                assignee: p
                    .assignee
                    .map(|(i, words)| (members[i].person.clone(), members[i].name.clone(), words)),
                text: p.text,
            })
            .collect())
    }
}

/// Items typed or dictated into the list's own box ("latte, pane e uova"): no cue needed, and every word is kept,
/// because nobody reviews them before they are on the list.
#[must_use]
pub fn split_items(text: &str) -> Vec<String> {
    regia_assist::list::split(text)
}

/// Trimmed, non-blank items; refuses the whole call if none is left or one carries a canary marker.
fn usable(items: &[String]) -> Result<Vec<String>, AppError> {
    let items: Vec<String> = items
        .iter()
        .map(|i| i.trim().to_owned())
        .filter(|i| !i.is_empty())
        .collect();
    if items.is_empty() {
        return Err(CaptureError::BlankText.into());
    }
    if items.iter().any(|i| has_canary(i)) {
        return Err(CaptureError::CanaryInput.into());
    }
    Ok(items)
}

fn on_list(objects: &[Envelope], text: &str) -> bool {
    let spesa = spesa_area(objects);
    objects.iter().any(|e| match e.object() {
        Object::Task(t) => {
            t.status == TaskStatus::Open
                && is_item(t, spesa)
                && item_key(&t.title.value) == item_key(text)
        }
        _ => false,
    })
}

/// An open, person-confirmed item in "Spesa" that keeps the provenance of `base`.
fn new_item(base: &Task, text: &str, area: AreaId) -> Result<Task, AppError> {
    let mut t = base.clone();
    t.header.id = ObjectId::new();
    text.clone_into(&mut t.title.value);
    t.title.assertion = Assertion::Confirmed;
    t.due = None;
    t.repeat = None;
    t.status = TaskStatus::Open;
    confirm_area(&t, area, "chosen by the person for the shopping list")
        .map_err(|e| AppError::Storage(e.to_string()))
}

/// Each item proposed on or before `until`, with the done items (newest first) it was read from. The audit says when each was bought and
/// when a proposal was skipped; no item name is in it.
fn suggestions_in(
    objects: &[Envelope],
    audit: &[AuditEvent],
    until: Date,
) -> Vec<(Suggestion, Vec<Task>)> {
    #[derive(Default)]
    struct History<'a> {
        open: bool,
        bought: Vec<(OffsetDateTime, &'a Task)>,
        skips: Vec<OffsetDateTime>,
    }
    let spesa = spesa_area(objects);
    let items: HashMap<ObjectId, (&Task, String)> = objects
        .iter()
        .filter_map(|e| match e.object() {
            Object::Task(t) if is_item(t, spesa) => {
                Some((t.header.id, (t, item_key(&t.title.value))))
            }
            _ => None,
        })
        .collect();
    // One pass over the items and one over the audit: this runs on every refresh of the app.
    let mut keys: BTreeMap<&str, History> = BTreeMap::new();
    for (t, key) in items.values() {
        if t.status == TaskStatus::Open {
            keys.entry(key).or_default().open = true;
        }
    }
    for e in audit {
        let Some((t, key)) = items.get(e.action()) else {
            continue;
        };
        let version = e.policy_version().as_str();
        if version == Op::Bought.policy_version() {
            // One purchase per item: an undone one counts from the last time.
            let bought = &mut keys.entry(key).or_default().bought;
            bought.retain(|(_, b)| b.header.id != t.header.id);
            bought.push((e.at().0, t));
        } else if version == Op::Skip.policy_version() {
            keys.entry(key).or_default().skips.push(e.at().0);
        }
    }
    let mut result = Vec::new();
    for (key, mut history) in keys {
        if history.open {
            continue;
        }
        let purchases: Vec<OffsetDateTime> = history.bought.iter().map(|(at, _)| *at).collect();
        let Some(h) = habit::next_due(&purchases, &history.skips) else {
            continue;
        };
        if h.due_on > until {
            continue;
        }
        history.bought.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        let bought: Vec<Task> = history.bought.iter().map(|(_, t)| (*t).clone()).collect();
        result.push((
            Suggestion {
                key: key.to_owned(),
                text: bought[0].title.value.clone(),
                every_days: h.every_days,
                last: h.last,
                trips: h.trips,
                due_on: h.due_on,
            },
            bought,
        ));
    }
    result.sort_by_key(|(s, _)| s.due_on);
    result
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
        assigned_to: None,
        mine: true,
        repeat: t.repeat.as_ref().map(|f| f.value),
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
    use time::UtcOffset;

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
        let Due::At { at, evidence, .. } = &c.proposal else {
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

    #[test]
    fn a_done_note_is_listed_and_can_be_opened_again() {
        let app = App::open(&dir("reopen")).unwrap();
        let id = app.capture("Chiamare il dentista", now()).unwrap().note.id;
        let due = now() + Duration::days(1);
        app.confirm(&id, due, now()).unwrap();
        assert!(
            matches!(app.reopen(&id, None, now()), Err(AppError::NotFound)),
            "already open"
        );
        let other = app.capture("Pagare il bollo", now()).unwrap().note.id;
        app.complete(&other, now()).unwrap();
        let later = now() + Duration::hours(1);
        app.complete(&id, later).unwrap();
        let done = app.done().unwrap();
        assert_eq!(done.len(), 2);
        assert_eq!((done[0].0.id.as_str(), done[0].1), (id.as_str(), later));

        let back = app.reopen(&id, None, later).unwrap();
        assert_eq!((back.due, back.due_confirmed), (Some(due), true));
        assert_eq!(app.reminders(later).unwrap().len(), 1, "reminded again");
        assert_eq!(app.done().unwrap().len(), 1);

        app.cancel(&id, later).unwrap();
        assert_eq!(app.done().unwrap().len(), 1, "discarded is not done");
        app.reopen(&id, None, later).unwrap();
        assert_eq!(app.notes().unwrap().len(), 1);
    }

    #[test]
    fn a_corrected_note_keeps_its_date_and_source() {
        let app = App::open(&dir("edit")).unwrap();
        let id = app.capture("Chiamare il dentsta", now()).unwrap().note.id;
        let due = now() + Duration::days(1);
        app.confirm(&id, due, now()).unwrap();
        let n = app.edit(&id, " Chiamare il dentista ", now()).unwrap();
        assert_eq!(n.text, "Chiamare il dentista");
        assert_eq!((n.due, n.due_confirmed), (Some(due), true));
        let objects = app.load().unwrap();
        let sourced = objects.iter().any(
            |e| matches!(e.object(), Object::Task(t) if t.title.provenance.sources().count() == 1),
        );
        assert!(sourced);
        for bad in ["  ", "CANARY-1-2"] {
            assert!(matches!(
                app.edit(&id, bad, now()),
                Err(AppError::Capture(_))
            ));
        }
        assert_eq!(app.notes().unwrap()[0].text, "Chiamare il dentista");
        let audit = serde_json::to_string(&app.audit().unwrap()).unwrap();
        assert!(!audit.contains("dentista"), "content-free: {audit}");
        let item = app.add_items(&["latte".to_owned()], now()).unwrap();
        assert!(matches!(
            app.edit(&item[0].id, "pane", now()),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn an_undone_purchase_is_back_on_the_list_and_counts_once() {
        let app = App::open(&dir("unbuy")).unwrap();
        weekly(&app);
        let at = now() + Duration::days(21);
        let id = app.add_items(&["Latte".to_owned()], at).unwrap()[0]
            .id
            .clone();
        app.bought(&id, at).unwrap();
        app.reopen(&id, None, at).unwrap();
        assert_eq!(app.list().unwrap().len(), 1, "only the one undone");
        let bought = at + Duration::days(7);
        app.bought(&id, bought).unwrap();
        let s = &app.suggestions(bought + Duration::days(60)).unwrap()[0];
        assert_eq!((s.trips, s.last), (4, bought.date()));
    }

    #[test]
    fn a_note_that_repeats_comes_back_when_done_until_it_is_stopped() {
        let app = App::open(&dir("repeat")).unwrap();
        let c = app
            .capture("Portare fuori la carta ogni lunedì alle 9", now())
            .unwrap();
        let id = c.note.id;
        assert_eq!(
            c.note.due, None,
            "nothing is stored before the person says so"
        );
        let read = c.repeat.unwrap();
        let Due::At { at: first, .. } = c.proposal else {
            panic!("{:?}", c.proposal)
        };
        let weekly = Repeat {
            every: read.every,
            unit: read.unit,
            from: Timestamp(first),
        };
        assert!(matches!(
            app.repeat(&id, Some(weekly), now()),
            Err(AppError::Due(DueError::Missing))
        ));
        app.confirm(&id, first, now()).unwrap();
        assert_eq!(
            app.repeat(&id, Some(weekly), now()).unwrap().repeat,
            Some(weekly)
        );

        // Late, it is still listed for its next times.
        let late = first + Duration::hours(2);
        assert_eq!(app.reminders(late).unwrap().len(), 1);
        let next = first + Duration::days(7);
        assert!(matches!(
            app.complete_until(&id, Some(first), late),
            Err(AppError::Due(DueError::NotFuture))
        ));
        let again = app.complete_until(&id, Some(next), late).unwrap();
        assert_eq!((again.status, again.due), (TaskStatus::Open, Some(next)));
        let back = app.reopen(&id, Some(first), late).unwrap();
        assert_eq!(back.due, Some(first), "the tick is undone");
        assert!(matches!(
            app.reopen(&id, None, late),
            Err(AppError::NotFound)
        ));

        app.repeat(&id, None, late).unwrap();
        app.complete_until(&id, Some(next), late).unwrap();
        assert!(app.notes().unwrap().is_empty(), "stopped: done is done");
        assert_eq!(app.done().unwrap().len(), 1);
    }

    fn buy(app: &App, text: &str, at: OffsetDateTime) {
        let added = app.add_items(&[text.to_owned()], at).unwrap();
        app.bought(&added[0].id, at).unwrap();
    }

    fn weekly(app: &App) {
        for d in [0, 7, 14] {
            buy(app, "Latte", now() + Duration::days(d));
        }
    }

    #[test]
    fn a_habit_is_proposed_when_due_accepted_with_its_evidence_and_survives_a_restart() {
        let d = dir("habit");
        let app = App::open(&d).unwrap();
        weekly(&app);
        assert!(
            app.suggestions(now() + Duration::days(20))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            app.next_suggestion(now() + Duration::days(20)).unwrap(),
            Some((now() + Duration::days(21)).date()),
            "known ahead of time, for the nudge"
        );
        assert_eq!(
            app.next_suggestion(now() + Duration::days(30)).unwrap(),
            Some((now() + Duration::days(30)).date()),
            "overdue means today"
        );
        assert_eq!(split_items("latte pane, e uova"), ["latte pane", "uova"]);

        let at = now() + Duration::days(21);
        let s = &app.suggestions(at).unwrap()[0];
        assert_eq!((s.key.as_str(), s.text.as_str()), ("latte", "Latte"));
        assert_eq!((s.every_days, s.trips), (7, 3));

        let item = app.accept_suggestion("latte", at).unwrap();
        assert_eq!(app.list().unwrap(), vec![item]);
        assert!(app.suggestions(at).unwrap().is_empty(), "on the list now");
        let objects = app.load().unwrap();
        let open = objects
            .iter()
            .find_map(|e| match e.object() {
                Object::Task(t) if t.status == TaskStatus::Open => Some(t),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            open.title.provenance.sources().count(),
            3,
            "three purchases"
        );
        assert!(matches!(
            app.accept_suggestion("latte", at),
            Err(AppError::NotFound)
        ));

        let audit = serde_json::to_string(&app.audit().unwrap()).unwrap();
        assert!(
            !audit.to_lowercase().contains("latte"),
            "content-free: {audit}"
        );
        assert_eq!(App::open(&d).unwrap().list().unwrap().len(), 1);
    }

    #[test]
    fn a_skipped_proposal_comes_back_one_interval_later() {
        let app = App::open(&dir("skip")).unwrap();
        weekly(&app);
        let at = now() + Duration::days(21);
        app.skip_suggestion("latte", at).unwrap();
        assert!(app.suggestions(at).unwrap().is_empty());
        assert!(
            app.suggestions(now() + Duration::days(27))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            app.suggestions(now() + Duration::days(28)).unwrap().len(),
            1
        );
        assert!(app.list().unwrap().is_empty(), "a skip adds nothing");
        assert!(matches!(
            app.skip_suggestion("pane", at),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn something_to_buy_by_a_day_keeps_the_day_next_to_the_item() {
        let app = App::open(&dir("dated-item")).unwrap();
        let c = app
            .capture("Compra il regalo per Anna entro venerdì", now())
            .unwrap();
        assert_eq!(c.items.unwrap().items, ["regalo per Anna"]);
        assert!(matches!(c.proposal, Due::Day { .. }), "{:?}", c.proposal);
    }

    #[test]
    fn a_dictated_list_is_filed_after_confirmation_and_keeps_the_notes_source() {
        let app = App::open(&dir("file")).unwrap();
        let c = app
            .capture("Comprare latte, pane e uova domani", now())
            .unwrap();
        let items = c.items.unwrap();
        assert_eq!(items.items, ["latte", "pane", "uova"]);
        assert!(
            app.list().unwrap().is_empty(),
            "nothing before the person confirms"
        );

        let mut edited = items.items;
        edited[2] = "uova bio".to_owned();
        let filed = app.file_to_list(&c.note.id, &edited, now()).unwrap();
        assert_eq!(filed.len(), 3);
        assert!(
            app.notes().unwrap().is_empty(),
            "the note is gone and items are not notes"
        );
        assert_eq!(app.list().unwrap().len(), 3);
        assert!(
            app.add_items(&["Il pane".to_owned()], now())
                .unwrap()
                .is_empty()
        );
        assert_eq!(app.list().unwrap().len(), 3);

        let objects = app.load().unwrap();
        let sources: Vec<_> = objects
            .iter()
            .filter_map(|e| match e.object() {
                Object::Source(s) => Some(s.id),
                _ => None,
            })
            .collect();
        assert_eq!(sources.len(), 1, "items cite the note's source");
        for e in &objects {
            if let Object::Task(t) = e.object()
                && t.status == TaskStatus::Open
            {
                assert_eq!(
                    t.title.provenance.sources().next().unwrap().source,
                    sources[0]
                );
                assert_eq!(t.title.assertion, Assertion::Confirmed);
            }
        }
        assert_eq!(
            app.audit().unwrap()[0].policy_version().as_str(),
            Op::File.policy_version()
        );
    }

    #[test]
    fn list_refusals_write_nothing() {
        let d = dir("list-refuse");
        let app = App::open(&d).unwrap();
        for bad in [vec!["CANARY-1-2".to_owned()], vec!["  ".to_owned()], vec![]] {
            assert!(matches!(
                app.add_items(&bad, now()),
                Err(AppError::Capture(_))
            ));
        }
        assert!(!d.join(OBJECTS).exists());
        let note = app.capture("Chiamare il dentista", now()).unwrap().note;
        assert!(matches!(
            app.bought(&note.id, now()),
            Err(AppError::NotFound)
        ));
        assert!(matches!(
            app.file_to_list("not-an-id", &["latte".to_owned()], now()),
            Err(AppError::NotFound)
        ));
        assert_eq!(app.notes().unwrap().len(), 1);
    }
}
