//! MVP-1 application facade (roadmap, 2026-12-10): the only surface the phone app calls.
//!
//! One person, one personal circle, everything on the device. A note is captured with its source (AR-06), the
//! due date is read by `norm-1` + R0 and stored as `Proposed`; only a person's confirmation makes it `Confirmed`,
//! and only a confirmed, future due date yields a reminder (README principles 1 and 2). Every confirmation,
//! cancellation and completion appends a content-free [`AuditEvent`].
//!
//! No policy engine runs here: no agent acts on anyone's behalf, a person confirms facts about their own notes
//! (ADR-005 and ADR-007 stay deferred).
//!
//! MVP-2 adds shopping lists (owner decision 2026-12-11): items are tasks in a person-confirmed "Spesa" area, a
//! purchase is a `Bought` audit record, and `habit-1` proposes putting an item back; nothing is added unasked.
//!
//! Storage: one `SQLite` database in the app's private directory (`store.rs`, ADR-002). A change, its audit record and
//! what the family must receive are one transaction. An unreadable row is an error: it is never dropped.

mod ask;
mod backup;
mod family;
mod legacy;
mod store;

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub use ask::{Answer, Found};
pub use backup::{BackupError, BackupStatus};
use family::kind_of;
pub use family::{Added, Closed, FamilyMember, FamilyStatus, Joiner, NewPlan, SyncReport};
pub use regia_assist::{
    appointment::Read as AppointmentRead,
    ask::{Question, What, Whose},
    due::{Chosen, Due, PIPELINE, Repeats},
    list::Items,
};
use regia_assist::{habit, list::item_key};
use regia_domain::{
    Appointment, AreaId, Assertion, AuditDecision, AuditEvent, AuditRecord, AuditResult, CircleId,
    Envelope, Fact, Object, ObjectId, PolicyVersion, PrincipalId, Provenance, Task, TaskStatus,
    UnsourcedReason,
    capture::{
        CaptureError, DueError, capture_text_with_source, confirm_appointment, confirm_area,
        confirm_due, has_canary, propose_due, reminder_due,
    },
};
pub use regia_domain::{Repeat, RepeatUnit, Timestamp};
pub use regia_share::ShareError;
use regia_share::ShareEventKind;
use serde::{Deserialize, Serialize};
use store::{DB, Store, Tx, status};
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
    /// A person chose when to be reminded of a note.
    Notices,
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
            Self::Notices => "mvp11-notices-1",
        }
    }
}

/// Keys of the store's `meta` table: who this is, the family, the backup.
const IDENTITY: &str = "identity";
const FAMILY: &str = "family";
const BACKUP: &str = "backup";
const LOCK: &str = ".lock";
/// The one area MVP-2 uses: where shopping items are filed (owner decision 2026-12-11).
const SPESA: &str = "Spesa";
/// How long a discarded note can be brought back (owner decision, 2026-12-27).
const BIN: Duration = Duration::days(30);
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
    /// Something stored cannot be read: it is never dropped silently.
    #[error("line {line} of {file} is unreadable")]
    Corrupt {
        /// File name inside the app directory, or the key of a stored value.
        file: &'static str,
        /// 1-based line or row number.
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
    /// Present for an appointment, which happens at `due`.
    pub appointment: Option<Planned>,
    /// When to remind, in minutes before `due`; none means at `due`.
    pub notices: Vec<u32>,
}

/// What an appointment says beyond its start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Planned {
    /// When it ends, if known.
    pub ends: Option<OffsetDateTime>,
    /// The family sees it.
    pub family: bool,
}

/// Whose an appointment is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who {
    /// This person's alone: it never leaves the phone.
    Me,
    /// Everyone's in the family.
    Everyone,
    /// One member's, by person id; the whole family sees it.
    Member(String),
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
    /// Present when the rules read an appointment rather than a thing to do.
    pub appointment: Option<AppointmentRead>,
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

/// The application state on one device. A clone is the same store: writes take turns.
#[derive(Debug, Clone)]
pub struct App {
    dir: PathBuf,
    store: Store,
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
        let store = {
            // The app and a background task may both be the first to open after an update.
            let _lock = lock(&dir.join(LOCK))?;
            legacy::move_in(dir)?;
            Store::open(&dir.join(DB))?
        };
        let tx = store.write()?;
        let id = match tx.meta::<Identity>(IDENTITY)? {
            Some(id) => id,
            None if tx.is_empty()? => {
                let id = Identity {
                    principal: PrincipalId::new(),
                    circle: CircleId::new(),
                };
                tx.set_meta(IDENTITY, &id)?;
                id
            }
            None => {
                return Err(AppError::Storage(
                    "the identity is missing but notes exist; restore a backup instead of starting over"
                        .to_owned(),
                ));
            }
        };
        tx.commit()?;
        Ok(Self {
            dir: dir.to_owned(),
            store,
            me: id.principal,
            circle: id.circle,
        })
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
        let first = repeat.as_ref().map_or(&proposal, |r| &r.first);
        let appointment = regia_assist::appointment::propose(text, first, now);
        let task = match &proposal {
            // The stored date of a note that repeats would say nothing of the repetition: it waits for the person.
            Due::At { at, .. } if *at > now && repeat.is_none() => {
                propose_due(&task, Timestamp(*at))?
            }
            _ => task,
        };
        let tx = self.store.write()?;
        tx.put_original(&source.id.to_string(), text)?;
        tx.put(Object::Source(source))?;
        tx.put(Object::Task(task.clone()))?;
        tx.commit()?;
        Ok(Captured {
            note: note(&task),
            proposal,
            repeat,
            pipeline: PIPELINE,
            items: regia_assist::list::propose_items(text),
            appointment,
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
            let confirmed = moved(task, due)?;
            reminder_due(&confirmed, None, Timestamp(now))?;
            Ok(confirmed)
        })
    }

    /// A person confirms that an open note is an appointment: when it starts and ends, whose it is and when to
    /// remind. Everyone's and a member's are shared; making a shared one private takes it away from the others.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] (shopping items included), [`AppError::Due`] when `starts` is not after `now` or `ends`
    /// is before it, [`AppError::Family`] when there is no such member or no family, or a storage error.
    pub fn plan(
        &self,
        id: &str,
        starts: OffsetDateTime,
        ends: Option<OffsetDateTime>,
        who: &Who,
        notices: &[u32],
        now: OffsetDateTime,
    ) -> Result<Note, AppError> {
        if ends.is_some_and(|e| e < starts) {
            return Err(DueError::NotFuture.into());
        }
        let assignees = match who {
            Who::Me => vec![],
            Who::Everyone => {
                self.members()?;
                vec![]
            }
            Who::Member(person) => vec![chosen(self.member(person)?)?],
        };
        self.update(id, now, Op::Confirm, |task| {
            if task.header.area.is_some() {
                return Err(AppError::NotFound);
            }
            let confirmed = confirm_due(task, Timestamp(starts))?;
            reminder_due(&confirmed, None, Timestamp(now))?;
            let mut planned = confirm_appointment(
                &confirmed,
                Appointment {
                    ends_at: ends.map(Timestamp),
                    family: *who != Who::Me,
                },
            )?;
            planned.assignees.clone_from(&assignees);
            planned.notices = tidy(notices);
            Ok(planned)
        })
    }

    /// A person chooses when to be reminded of an open note, in minutes before its date.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] or a storage error.
    pub fn notices(
        &self,
        id: &str,
        notices: &[u32],
        now: OffsetDateTime,
    ) -> Result<Note, AppError> {
        self.update(id, now, Op::Notices, |task| {
            let mut t = task.clone();
            t.notices = tidy(notices);
            Ok(t)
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
        let tx = self.store.read()?;
        let (tasks, records): (Vec<_>, Vec<_>) = tx
            .closed(Op::Complete, i64::MIN, i64::MAX, DONE_SHOWN)?
            .into_iter()
            .unzip();
        let notes = Self::notes_of(&tx, &tasks)?;
        Ok(notes
            .into_iter()
            .zip(records.iter().map(|r| r.at().0))
            .collect())
    }

    /// The notes discarded in the last 30 days, newest first, each with when: [`App::reopen`] brings one back.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn bin(&self, now: OffsetDateTime) -> Result<Vec<(Note, OffsetDateTime)>, AppError> {
        let tx = self.store.read()?;
        let since = (now - BIN).unix_timestamp();
        let (tasks, records): (Vec<_>, Vec<_>) = tx
            .closed(Op::Cancel, since, i64::MAX, usize::MAX)?
            .into_iter()
            .unzip();
        let notes = Self::notes_of(&tx, &tasks)?;
        Ok(notes
            .into_iter()
            .zip(records.iter().map(|r| r.at().0))
            .collect())
    }

    /// Deletes for good what was discarded more than 30 days before `now`: the text, not only the entry. The app
    /// calls it with its hourly job. Returns how many.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn empty_bin(&self, now: OffsetDateTime) -> Result<usize, AppError> {
        let tx = self.store.write()?;
        let n = tx.empty_bin((now - BIN).unix_timestamp())?;
        tx.commit()?;
        if n > 0 {
            self.store.settle()?;
        }
        Ok(n)
    }

    /// The words note `id` was first captured with, when they are not the ones it has now.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] or a storage error.
    pub fn original(&self, id: &str) -> Result<Option<String>, AppError> {
        let tx = self.store.read()?;
        let id: ObjectId = id.parse().map_err(|_| AppError::NotFound)?;
        let task = tx.task(id)?.ok_or(AppError::NotFound)?;
        let Some(source) = task.title.provenance.sources().next() else {
            return Ok(None);
        };
        Ok(tx
            .original(source.source)?
            .filter(|said| said.trim() != task.title.value.trim()))
    }

    /// Open notes, the soonest due first, notes without a date last.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn notes(&self) -> Result<Vec<Note>, AppError> {
        let tx = self.store.read()?;
        let open = status(TaskStatus::Open);
        let tasks = tx.tasks("status = ?1 AND item = 0", &[&open])?;
        let mut notes = Self::notes_of(&tx, &tasks)?;
        notes.sort_by_key(|n| (n.due.is_none(), n.due));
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
        // Two phones can add "latte" while apart: one row, and buying it closes both.
        let mut seen = HashSet::new();
        Ok(open_items(&self.store.read()?)?
            .iter()
            .filter(|t| seen.insert(item_key(&t.title.value)))
            .map(note)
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
        let tx = self.store.write()?;
        let base = tx
            .task(id)?
            .filter(|t| t.status == TaskStatus::Open)
            .ok_or(AppError::NotFound)?;
        let area = tx.spesa_or_new()?;
        let mut listed = keys(&open_items(&tx)?);
        let mut added = Vec::new();
        for text in items {
            if listed.insert(item_key(&text)) {
                let item = new_item(&base, &text, area)?;
                tx.put(Object::Task(item.clone()))?;
                Self::share(&tx, &item, Some(ShareEventKind::Added), now, self.me)?;
                added.push(note(&item));
            }
        }
        tx.put(Object::Task(with_status(&base, TaskStatus::Cancelled)))?;
        tx.add_audit(&self.record(&base, now, Op::File)?)?;
        tx.commit()?;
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
        let tx = self.store.write()?;
        let area = tx.spesa_or_new()?;
        let mut listed = keys(&open_items(&tx)?);
        let mut added = Vec::new();
        for text in items {
            if !listed.insert(item_key(&text)) {
                continue;
            }
            let (source, task) =
                capture_text_with_source(&text, self.circle, Timestamp(now), self.me)?;
            let item = new_item(&task, &text, area)?;
            tx.put_original(&source.id.to_string(), &text)?;
            tx.put(Object::Source(source))?;
            tx.put(Object::Task(item.clone()))?;
            if added.is_empty() {
                tx.add_audit(&self.record(&item, now, Op::Add)?)?;
            }
            Self::share(&tx, &item, Some(ShareEventKind::Added), now, self.me)?;
            added.push(note(&item));
        }
        tx.commit()?;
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
        Ok(suggestions_in(&self.store.read()?, now.date())?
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
        Ok(suggestions_in(&self.store.read()?, Date::MAX)?
            .first()
            .map(|(s, _)| s.due_on.max(now.date())))
    }

    /// A person puts a proposed item back on the list. The new item cites the earlier purchases.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] when `key` is no longer proposed, or a storage error.
    pub fn accept_suggestion(&self, key: &str, now: OffsetDateTime) -> Result<Note, AppError> {
        let tx = self.store.write()?;
        let (_, bought) = suggestions_in(&tx, now.date())?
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
        tx.put(Object::Task(item.clone()))?;
        tx.add_audit(&self.record(&item, now, Op::Accept)?)?;
        Self::share(&tx, &item, Some(ShareEventKind::Added), now, self.me)?;
        tx.commit()?;
        Ok(note(&item))
    }

    /// A person does not want a proposed item now: the next proposal is one usual interval after today.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] when `key` is no longer proposed, or a storage error.
    pub fn skip_suggestion(&self, key: &str, now: OffsetDateTime) -> Result<(), AppError> {
        let tx = self.store.write()?;
        let (_, bought) = suggestions_in(&tx, now.date())?
            .into_iter()
            .find(|(s, _)| s.key == key)
            .ok_or(AppError::NotFound)?;
        tx.add_audit(&self.record(&bought[0], now, Op::Skip)?)?;
        let skipped = Some(ShareEventKind::Skipped);
        Self::share(&tx, &bought[0], skipped, now, self.me)?;
        tx.commit()
    }

    /// The content-free audit trail, oldest first.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn audit(&self) -> Result<Vec<AuditEvent>, AppError> {
        self.store.read()?.audit()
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
        let tx = self.store.write()?;
        let undo = op == Op::Reopen;
        let may_change =
            |t: &Task| (t.status == TaskStatus::Open) != undo || undo && t.repeat.is_some();
        let task = tx.task(id)?.filter(may_change).ok_or(AppError::NotFound)?;
        let mut updated = change(&task)?;
        if is_shared(&task, tx.spesa()?) && !is_shared(&updated, tx.spesa()?) {
            // Private from now on: the shared one is closed for everyone, and this is another note.
            let closed = with_status(&task, TaskStatus::Cancelled);
            tx.put(Object::Task(closed.clone()))?;
            tx.add_audit(&self.record(&closed, now, Op::Cancel)?)?;
            let kind = Some(ShareEventKind::Cancelled);
            Self::share(&tx, &closed, kind, now, self.me)?;
            updated.header.id = ObjectId::new();
            updated.header.circle = self.circle;
        }
        tx.put(Object::Task(updated.clone()))?;
        tx.add_audit(&self.record(&updated, now, op)?)?;
        Self::share(&tx, &updated, kind_of(op), now, self.me)?;
        // Undoing one purchase must not bring back every earlier one of the same name.
        if is_item(&task, tx.spesa()?) && !undo {
            let same = item_key(&task.title.value);
            for twin in open_items(&tx)? {
                if twin.header.id != id && item_key(&twin.title.value) == same {
                    // Closed without a second purchase, here and for the others.
                    let twin = change(&twin)?;
                    tx.put(Object::Task(twin.clone()))?;
                    tx.add_audit(&self.record(&twin, now, Op::Cancel)?)?;
                    let closed = Some(ShareEventKind::Cancelled);
                    Self::share(&tx, &twin, closed, now, self.me)?;
                }
            }
        }
        let n = Self::notes_of(&tx, std::slice::from_ref(&updated))?.remove(0);
        tx.commit()?;
        Ok(n)
    }

    /// The content-free record of what this person did.
    fn record(&self, task: &Task, now: OffsetDateTime, op: Op) -> Result<AuditEvent, AppError> {
        AuditEvent::new(AuditRecord {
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
        .map_err(|e| AppError::Storage(e.to_string()))
    }
}

/// One holder at a time for the file at `path`, across isolates and processes (std advisory lock).
fn lock(path: &Path) -> Result<fs::File, AppError> {
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(|e| storage("lock", &e))?;
    file.lock().map_err(|e| storage("lock", &e))?;
    Ok(file)
}

/// Open shopping items, in the order they were added.
fn open_items(tx: &Tx<'_>) -> Result<Vec<Task>, AppError> {
    let open = status(TaskStatus::Open);
    tx.tasks("status = ?1 AND item = 1", &[&open])
}

/// What identifies each item.
fn keys(items: &[Task]) -> HashSet<String> {
    items.iter().map(|t| item_key(&t.title.value)).collect()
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

/// `task` at another time a person chose; an appointment keeps its length.
fn moved(task: &Task, due: OffsetDateTime) -> Result<Task, AppError> {
    let mut t = confirm_due(task, Timestamp(due))?;
    if let (Some(a), Some(was)) = (&mut t.appointment, &task.due) {
        a.value.ends_at = a
            .value
            .ends_at
            .map(|end| Timestamp(end.0 + (due - was.value.0)));
    }
    Ok(t)
}

/// Each time once, the earliest first.
fn tidy(notices: &[u32]) -> Vec<u32> {
    let mut n = notices.to_vec();
    n.sort_unstable_by(|a, b| b.cmp(a));
    n.dedup();
    n
}

/// Whether the family has it: a list item, something given to a member, an appointment everyone sees.
fn is_shared(t: &Task, spesa: Option<AreaId>) -> bool {
    is_item(t, spesa)
        || !t.assignees.is_empty()
        || t.appointment.as_ref().is_some_and(|a| a.value.family)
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

/// What a photographed sheet is about, read as `lines` with their heights: its title and when. None when no line says
/// when, and the person chooses from the whole text.
#[must_use]
pub fn gist(lines: &[(String, u32)], now: OffsetDateTime) -> Option<String> {
    regia_assist::sheet::gist(lines, now)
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

/// An open, person-confirmed item in "Spesa" that keeps the provenance of `base`.
fn new_item(base: &Task, text: &str, area: AreaId) -> Result<Task, AppError> {
    let mut t = base.clone();
    t.header.id = ObjectId::new();
    text.clone_into(&mut t.title.value);
    t.title.assertion = Assertion::Confirmed;
    t.due = None;
    t.repeat = None;
    t.appointment = None;
    t.notices = vec![];
    t.status = TaskStatus::Open;
    confirm_area(&t, area, "chosen by the person for the shopping list")
        .map_err(|e| AppError::Storage(e.to_string()))
}

/// Each item proposed on or before `until`, with the done items (newest first) it was read from. The audit says when each was bought and
/// when a proposal was skipped; no item name is in it.
fn suggestions_in(tx: &Tx<'_>, until: Date) -> Result<Vec<(Suggestion, Vec<Task>)>, AppError> {
    #[derive(Default)]
    struct History<'a> {
        open: bool,
        bought: Vec<(OffsetDateTime, &'a Task)>,
        skips: Vec<OffsetDateTime>,
    }
    let tasks = tx.tasks("item = 1", &[])?;
    let items: HashMap<ObjectId, (&Task, String)> = tasks
        .iter()
        .map(|t| (t.header.id, (t, item_key(&t.title.value))))
        .collect();
    // One pass over the items and one over the audit: this runs on every refresh of the app.
    let mut keys: BTreeMap<&str, History> = BTreeMap::new();
    for (t, key) in items.values() {
        if t.status == TaskStatus::Open {
            keys.entry(key).or_default().open = true;
        }
    }
    for e in &tx.audit_with(Op::Bought, Op::Skip)? {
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
    Ok(result)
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
        appointment: t.appointment.as_ref().map(|f| Planned {
            ends: f.value.ends_at.map(|e| e.0),
            family: f.value.family,
        }),
        notices: t.notices.clone(),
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
    fn a_change_that_fails_half_way_changes_nothing() {
        let app = App::open(&dir("half")).unwrap();
        let c = app.capture("Chiamare il dentista", now()).unwrap();
        app.add_items(&["Pane".to_owned()], now()).unwrap();
        // The last step of every change is queueing it for the family: with an unreadable one, it fails there.
        let tx = app.store.write().unwrap();
        tx.set_meta(FAMILY, &"damaged").unwrap();
        tx.commit().unwrap();
        let state = || {
            let tx = app.store.read().unwrap();
            (tx.objects().unwrap(), tx.audit().unwrap())
        };
        let before = state();
        let id = &c.note.id;
        let due = now() + Duration::days(1);
        assert!(app.complete(id, now()).is_err());
        assert!(app.confirm(id, due, now()).is_err());
        assert!(app.add_items(&["Latte".to_owned()], now()).is_err());
        assert!(app.file_to_list(id, &["Uova".to_owned()], now()).is_err());
        assert_eq!(state(), before);
        app.leave_family().unwrap();
        assert!(app.complete(id, now()).is_ok());
    }

    #[test]
    fn a_lost_identity_is_not_silently_replaced() {
        let d = dir("identity");
        let app = App::open(&d).unwrap();
        app.capture("Comprare latte", now()).unwrap();
        let tx = app.store.write().unwrap();
        tx.set_meta(IDENTITY, &"damaged").unwrap();
        tx.commit().unwrap();
        assert!(matches!(
            App::open(&d),
            Err(AppError::Corrupt { file: IDENTITY, .. })
        ));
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
    fn an_unreadable_note_is_an_error_and_never_left_out() {
        let d = dir("corrupt");
        let app = App::open(&d).unwrap();
        app.capture("Comprare latte", now()).unwrap();
        let raw = rusqlite::Connection::open(d.join(DB)).unwrap();
        raw.execute("UPDATE object SET json = '{' WHERE kind = 'task'", [])
            .unwrap();
        assert!(matches!(
            app.notes(),
            Err(AppError::Corrupt { file: DB, line: 2 })
        ));
    }

    #[test]
    fn a_store_made_by_a_newer_app_is_refused() {
        let d = dir("newer");
        App::open(&d).unwrap();
        let raw = rusqlite::Connection::open(d.join(DB)).unwrap();
        raw.pragma_update(None, "user_version", 99).unwrap();
        assert!(matches!(App::open(&d), Err(AppError::Storage(_))));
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
        let objects = app.store.read().unwrap().objects().unwrap();
        let sourced = objects.iter().any(
            |e| matches!(e.object(), Object::Task(t) if t.title.provenance.sources().count() == 1),
        );
        assert!(sourced);
        assert_eq!(
            app.original(&id).unwrap().as_deref(),
            Some("Chiamare il dentsta"),
            "what was said is kept"
        );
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
    fn an_appointment_has_an_end_and_notices_and_refuses_nonsense() {
        let app = App::open(&dir("plan")).unwrap();
        let c = app
            .capture("Riunione domani dalle 16 alle 18", now())
            .unwrap();
        let Due::At { at, .. } = c.proposal else {
            panic!("{:?}", c.proposal)
        };
        let ends = c.appointment.unwrap().ends;
        assert_eq!(ends, Some(at + Duration::hours(2)));
        let plan = |starts, ends, who: &Who| {
            app.plan(&c.note.id, starts, ends, who, &[60, 780, 60], now())
        };
        let early = Some(at - Duration::hours(1));
        assert!(matches!(plan(at, early, &Who::Me), Err(AppError::Due(_))));
        assert!(matches!(
            plan(now(), None, &Who::Me),
            Err(AppError::Due(DueError::NotFuture))
        ));
        assert!(matches!(
            plan(at, ends, &Who::Everyone),
            Err(AppError::Family(_))
        ));
        let n = plan(at, ends, &Who::Me).unwrap();
        assert_eq!(n.notices, [780, 60]);
        assert_eq!(app.notices(&n.id, &[], now()).unwrap().notices, [0; 0]);
        assert_eq!(app.notes().unwrap()[0].appointment, n.appointment);
        let c = app.capture("Chiamare il dentista domani", now()).unwrap();
        assert_eq!(c.appointment, None, "a thing to do");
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
        let objects = app.store.read().unwrap().objects().unwrap();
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

        let objects = app.store.read().unwrap().objects().unwrap();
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
        assert!(app.store.read().unwrap().is_empty().unwrap());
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
