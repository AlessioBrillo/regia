//! MVP-3: the family circle (owner decision 2026-12-14, ADR-003 and ADR-004 trials).
//!
//! Shared: open shopping items, and tasks assigned to a member. Personal notes never leave the device. The device
//! store stays the truth; a shared change is also queued in `family.json` and sent by [`App::sync`], which applies
//! everything in relay order. A change made on top of a state someone else has replaced is applied and reported.
//! The network is never used while the store lock is held.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
};

use regia_domain::{
    AuditDecision, AuditEvent, AuditRecord, AuditResult, CircleId, DeviceId, Envelope, Object,
    ObjectId, PersonId, PolicyVersion, Source, Task, TaskStatus, Timestamp,
    capture::{confirm_due, reminder_due},
};
use regia_share::{
    Body, Change, DeviceKeys, Invite, JoinRequest, Member, Op as SharedOp, PROTOCOL, Relay, Roster,
    ShareError, ShareEvent, ShareEventKind, random_secret, secret_hash, verification_code,
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    App, AppError, Note, Op, chosen, envelope, is_item, note, spesa_area, storage, write_atomic,
};

pub(crate) const FAMILY: &str = "family.json";
const SYNC_LOCK: &str = ".sync-lock";
/// Changes per operation, so that a snapshot stays well under the relay's request limit.
const CHUNK: usize = 50;
/// Invites the admin still expects an answer to.
const MAX_INVITES: usize = 5;

/// A member as the app shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyMember {
    /// Device id, to remove it.
    pub device: String,
    /// Person id, to assign a reminder.
    pub person: String,
    /// The name the admin gave.
    pub name: String,
    /// Whether it is this phone.
    pub me: bool,
}

/// The family as this phone knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyStatus {
    /// Whether this phone manages the membership.
    pub admin: bool,
    /// Joined but not approved yet.
    pub waiting: bool,
    /// The code to read to the admin while waiting.
    pub code: Option<String>,
    /// The relay refused this device: it was removed.
    pub removed: bool,
    /// Current members.
    pub members: Vec<FamilyMember>,
    /// Changes not yet sent.
    pub unsent: usize,
    /// Last complete sync.
    pub last_sync: Option<OffsetDateTime>,
}

/// A device asking to join, authenticated with an invite this phone made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Joiner {
    /// Device id, to approve it.
    pub device: String,
    /// The code the newcomer must be showing.
    pub code: String,
}

/// An item someone else added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Added {
    /// Item text.
    pub text: String,
    /// Who added it.
    pub by: String,
}

/// A reminder this phone's person gave to someone, closed by another member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closed {
    /// Reminder text.
    pub text: String,
    /// Who closed it.
    pub by: String,
    /// Done, or deleted without being done.
    pub done: bool,
}

/// What a sync brought.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncReport {
    /// Items other people put on the list.
    pub added: Vec<Added>,
    /// Reminders newly assigned to this phone's person.
    pub assigned: Vec<Note>,
    /// Reminders this phone's person gave to someone and that another member closed.
    pub closed: Vec<Closed>,
    /// Texts of objects two people changed at once: the later change won.
    pub conflicts: Vec<String>,
    /// Still waiting for approval.
    pub waiting: bool,
    /// This device is not a member anymore.
    pub removed: bool,
    /// Another member's app is newer: nothing more is read or sent until this one is updated.
    pub outdated: bool,
}

/// Where an applied change came from.
struct Origin {
    author: DeviceId,
    seq: u64,
    snapshot: bool,
}

/// The first changes of the outbox, on their way as one operation. Written before sending: if the answer is lost, the
/// operation is recognised when it comes back, or sent again as the same one.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sending {
    id: Uuid,
    count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rev {
    seq: u64,
    author: DeviceId,
}

/// Everything about the family, in the app's private directory. It holds this device's private keys.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    relay: String,
    circle: CircleId,
    token: String,
    device: DeviceId,
    keys: String,
    admin_key: String,
    /// Pairing secrets of the invites not yet used (admin only).
    invites: Vec<String>,
    roster: Roster,
    cursor: u64,
    revs: BTreeMap<ObjectId, Rev>,
    /// Operations already applied. `ponytail:` grows with every operation; prune by cursor age if it matters.
    seen: BTreeSet<Uuid>,
    outbox: Vec<Change>,
    #[serde(default)]
    sending: Option<Sending>,
    /// The admin changed the membership and has not sent roster and snapshot yet.
    publish_roster: bool,
    /// A newcomer's own items have not been queued yet.
    publish_existing: bool,
    removed: bool,
    #[serde(with = "time::serde::rfc3339::option")]
    last_sync: Option<OffsetDateTime>,
}

impl State {
    fn keys(&self) -> Result<DeviceKeys, AppError> {
        DeviceKeys::from_secret(&self.keys).map_err(AppError::Family)
    }

    fn relay(&self) -> Result<Relay, AppError> {
        Relay::new(&self.relay, self.circle, &self.token).map_err(AppError::Family)
    }

    fn is_admin(&self) -> bool {
        self.keys().is_ok_and(|k| k.verifier() == self.admin_key)
    }

    fn me(&self) -> Option<&Member> {
        self.roster.members.iter().find(|m| m.device == self.device)
    }

    /// Operation `id` is on the relay: its changes leave the outbox. Later ones were appended behind them.
    fn sent(&mut self, id: Uuid) {
        if let Some(s) = self.sending.take_if(|s| s.id == id) {
            self.outbox.drain(..s.count.min(self.outbox.len()));
        }
    }

    fn name_of(&self, device: DeviceId) -> String {
        self.roster
            .members
            .iter()
            .find(|m| m.device == device)
            .map_or_else(String::new, |m| m.name.clone())
    }
}

impl App {
    /// The family, if this phone has one.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn family(&self) -> Result<Option<FamilyStatus>, AppError> {
        let Some(state) = self.state()? else {
            return Ok(None);
        };
        let waiting = state.me().is_none() && !state.removed;
        let keys = state.keys()?;
        Ok(Some(FamilyStatus {
            admin: state.is_admin(),
            waiting,
            code: waiting.then(|| verification_code(&keys.recipient(), &keys.verifier())),
            removed: state.removed,
            members: state
                .roster
                .members
                .iter()
                .map(|m| FamilyMember {
                    device: m.device.to_string(),
                    person: m.person.to_string(),
                    name: m.name.clone(),
                    me: m.device == state.device,
                })
                .collect(),
            unsent: state.outbox.len(),
            last_sync: state.last_sync,
        }))
    }

    /// Creates the family on the relay with this phone as admin. From now on the shopping list is shared with
    /// whoever the admin approves.
    ///
    /// # Errors
    ///
    /// [`AppError::Family`] for a blank name, a bad address, a wrong key, an existing family or no network.
    pub fn create_family(
        &self,
        relay_url: &str,
        create_key: &str,
        name: &str,
    ) -> Result<(), AppError> {
        let name = member_name(name)?;
        self.require_no_family()?;
        let keys = DeviceKeys::generate().map_err(AppError::Family)?;
        let (circle, device) = (CircleId::new(), DeviceId::new());
        let relay = Relay::new(relay_url, circle, "").map_err(AppError::Family)?;
        let token = relay
            .create(create_key.trim(), device)
            .map_err(AppError::Family)?;
        let me = Member {
            device,
            principal: self.me,
            person: PersonId::new(),
            name,
            recipient: keys.recipient(),
            verifier: keys.verifier(),
        };
        let state = State {
            relay: relay_url.trim().to_owned(),
            circle,
            token,
            device,
            admin_key: keys.verifier(),
            keys: keys.to_secret(),
            invites: vec![],
            roster: Roster {
                version: 1,
                members: vec![me],
            },
            cursor: 0,
            revs: BTreeMap::new(),
            seen: BTreeSet::new(),
            outbox: vec![],
            sending: None,
            publish_roster: false,
            publish_existing: false,
            removed: false,
            last_sync: None,
        };
        let _lock = self.lock()?;
        self.put_state(&state)
    }

    /// Admin: a single-use invite code to send to one person.
    ///
    /// # Errors
    ///
    /// [`AppError::Family`] when this phone is not the admin or the relay cannot be reached.
    pub fn invite(&self) -> Result<String, AppError> {
        let state = self.admin_state()?;
        let relay_secret = random_secret().map_err(AppError::Family)?;
        let pairing_secret = random_secret().map_err(AppError::Family)?;
        state
            .relay()?
            .invite(&secret_hash(&relay_secret))
            .map_err(AppError::Family)?;
        let code = Invite {
            relay: state.relay.clone(),
            circle: state.circle,
            relay_secret,
            pairing_secret: pairing_secret.clone(),
            admin: state.admin_key.clone(),
        }
        .encode();
        self.edit_state(|s| {
            s.invites.push(pairing_secret);
            let excess = s.invites.len().saturating_sub(MAX_INVITES);
            s.invites.drain(..excess);
        })?;
        Ok(code)
    }

    /// Asks to join with a pasted invite code. Returns the code to read to the admin.
    ///
    /// # Errors
    ///
    /// [`AppError::Family`] for an unreadable or used code, an existing family or no network.
    pub fn join_family(&self, code: &str) -> Result<String, AppError> {
        let invite = Invite::decode(code).map_err(AppError::Family)?;
        self.require_no_family()?;
        let keys = DeviceKeys::generate().map_err(AppError::Family)?;
        let device = DeviceId::new();
        let request = JoinRequest::new(
            &invite.pairing_secret,
            device,
            self.me,
            keys.recipient(),
            keys.verifier(),
        );
        let token = Relay::new(&invite.relay, invite.circle, "")
            .and_then(|r| r.join(&invite.relay_secret, &request))
            .map_err(AppError::Family)?;
        let shown = verification_code(&keys.recipient(), &keys.verifier());
        let state = State {
            relay: invite.relay,
            circle: invite.circle,
            token,
            device,
            keys: keys.to_secret(),
            admin_key: invite.admin,
            invites: vec![],
            roster: Roster::default(),
            cursor: 0,
            revs: BTreeMap::new(),
            seen: BTreeSet::new(),
            outbox: vec![],
            sending: None,
            publish_roster: false,
            publish_existing: true,
            removed: false,
            last_sync: None,
        };
        let _lock = self.lock()?;
        self.put_state(&state)?;
        Ok(shown)
    }

    /// Admin: who is asking to join. Requests not made with one of this phone's invites are not listed.
    ///
    /// # Errors
    ///
    /// [`AppError::Family`].
    pub fn pending_members(&self) -> Result<Vec<Joiner>, AppError> {
        let state = self.admin_state()?;
        Ok(state
            .relay()?
            .pending()
            .map_err(AppError::Family)?
            .into_iter()
            .map(|p| p.request)
            .filter(|r| state.invites.iter().any(|s| r.authentic(s)))
            .map(|r| Joiner {
                device: r.device.to_string(),
                code: verification_code(&r.recipient, &r.verifier),
            })
            .collect())
    }

    /// Admin: approves a device whose code was compared. Approving a name that is already a member replaces that
    /// person's phone, which keeps their reminders.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] when no authentic request has this id, or [`AppError::Family`].
    pub fn approve_member(
        &self,
        device: &str,
        name: &str,
        now: OffsetDateTime,
    ) -> Result<(), AppError> {
        let name = member_name(name)?;
        let state = self.admin_state()?;
        let relay = state.relay()?;
        let (request, used) = relay
            .pending()
            .map_err(AppError::Family)?
            .into_iter()
            .map(|p| p.request)
            .filter(|r| r.device.to_string() == device)
            .find_map(|r| {
                let used = state.invites.iter().find(|s| r.authentic(s))?.clone();
                Some((r, used))
            })
            .ok_or(AppError::NotFound)?;
        let replaced = state
            .roster
            .members
            .iter()
            .find(|m| m.device != state.device && m.name.eq_ignore_ascii_case(&name))
            .cloned();
        if state
            .me()
            .is_some_and(|m| m.name.eq_ignore_ascii_case(&name))
        {
            return Err(AppError::Family(ShareError::Invalid(
                "name: it is already yours",
            )));
        }
        if let Some(old) = &replaced {
            relay.remove(old.device).map_err(AppError::Family)?;
        }
        let epoch = relay.activate(request.device).map_err(AppError::Family)?;
        let member = Member {
            device: request.device,
            principal: request.principal,
            person: replaced.as_ref().map_or_else(PersonId::new, |m| m.person),
            name,
            recipient: request.recipient,
            verifier: request.verifier,
        };
        self.edit_state(|s| {
            s.invites.retain(|i| *i != used);
            s.roster
                .members
                .retain(|m| Some(m.device) != replaced.as_ref().map(|o| o.device));
            s.roster.members.push(member);
            s.roster.version = epoch;
            s.publish_roster = true;
        })?;
        // Done on the relay: if publishing fails now, the next sync does it.
        let _ = self.sync(now);
        Ok(())
    }

    /// Admin: removes a member. They keep what they already have and receive nothing new.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`] or [`AppError::Family`].
    pub fn remove_member(&self, device: &str, now: OffsetDateTime) -> Result<(), AppError> {
        let state = self.admin_state()?;
        let id = state
            .roster
            .members
            .iter()
            .find(|m| m.device.to_string() == device && m.device != state.device)
            .map(|m| m.device)
            .ok_or(AppError::NotFound)?;
        let epoch = state.relay()?.remove(id).map_err(AppError::Family)?;
        self.edit_state(|s| {
            s.roster.members.retain(|m| m.device != id);
            s.roster.version = epoch;
            s.publish_roster = true;
        })?;
        let _ = self.sync(now);
        Ok(())
    }

    /// Admin: deletes the family from the relay, then leaves it. Everyone keeps what already arrived; their phones
    /// learn at the next sync that the family is gone.
    ///
    /// # Errors
    ///
    /// [`AppError::Family`] when this phone is not the admin or the relay cannot be reached: nothing changes then.
    pub fn delete_family(&self) -> Result<(), AppError> {
        match self.admin_state()?.relay()?.delete() {
            // Gone already: an earlier answer was lost, or nobody used it for a year.
            Ok(()) | Err(ShareError::Removed) => self.leave_family(),
            Err(e) => Err(AppError::Family(e)),
        }
    }

    /// Stops sharing on this phone and forgets its keys. The notes and items stay. The admin removes the member on
    /// their side.
    ///
    /// # Errors
    ///
    /// A storage error.
    pub fn leave_family(&self) -> Result<(), AppError> {
        let _lock = self.lock()?;
        match fs::remove_file(self.dir.join(FAMILY)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(storage(FAMILY, &e)),
        }
    }

    /// A person assigns an open note to a member and confirms its due date: it is shared, and only that member is
    /// reminded.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`], [`AppError::Due`] or [`AppError::Family`] when there is no such member.
    pub fn assign(
        &self,
        id: &str,
        person: &str,
        due: OffsetDateTime,
        now: OffsetDateTime,
    ) -> Result<Note, AppError> {
        let state = self.state()?.ok_or_else(no_family)?;
        let person: PersonId = state
            .roster
            .members
            .iter()
            .find(|m| m.person.to_string() == person)
            .map(|m| m.person)
            .ok_or(AppError::Family(ShareError::Invalid("member")))?;
        self.update(id, now, Op::Confirm, |task| {
            let mut confirmed = confirm_due(task, Timestamp(due))?;
            reminder_due(&confirmed, None, Timestamp(now))?;
            confirmed.assignees = vec![chosen(person)?];
            Ok(confirmed)
        })
    }

    /// Sends the queued changes and applies everything new, in relay order. Without a family it does nothing.
    ///
    /// # Errors
    ///
    /// [`AppError::Family`] when the relay cannot be reached; nothing queued is lost.
    pub fn sync(&self, now: OffsetDateTime) -> Result<SyncReport, AppError> {
        let mut report = SyncReport::default();
        if self.state()?.is_none() {
            return Ok(report);
        }
        // One sync at a time, across the app and its background task; the store lock is not held on the network.
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.dir.join(SYNC_LOCK))
            .map_err(|e| storage(SYNC_LOCK, &e))?;
        lock.lock().map_err(|e| storage(SYNC_LOCK, &e))?;
        match self.exchange(&mut report) {
            Ok(()) => self.edit_state(|s| s.last_sync = Some(now))?,
            Err(AppError::Family(ShareError::NotApproved)) => report.waiting = true,
            Err(AppError::Family(ShareError::Removed)) => {
                report.removed = true;
                self.edit_state(|s| s.removed = true)?;
            }
            // The membership moved under us: the next sync has the new roster.
            Err(AppError::Family(ShareError::Stale)) => {}
            Err(AppError::Family(ShareError::Newer)) => report.outdated = true,
            Err(e) => return Err(e),
        }
        Ok(report)
    }

    fn exchange(&self, report: &mut SyncReport) -> Result<(), AppError> {
        let epoch = self.pull(report)?;
        if self.push(epoch)? {
            self.pull(report)?;
        }
        Ok(())
    }

    /// Applies every operation after the cursor. Returns the relay's membership epoch.
    fn pull(&self, report: &mut SyncReport) -> Result<u64, AppError> {
        loop {
            let state = self.state()?.ok_or_else(no_family)?;
            let page = state
                .relay()?
                .pull(state.cursor)
                .map_err(AppError::Family)?;
            if page.ops.is_empty() {
                return Ok(page.epoch);
            }
            let keys = state.keys()?;
            let _lock = self.lock()?;
            let mut state = self.state()?.ok_or_else(no_family)?;
            let mut objects = self.load()?;
            let mut audit = self.audit()?;
            let known = audit.len();
            let before = state.cursor;
            let mut newer = false;
            for sealed in &page.ops {
                let opened = sealed.bytes().and_then(|bytes| {
                    regia_share::open(&keys, &bytes, state.circle, |author, body| {
                        let member = || {
                            let by = state.roster.members.iter().find(|m| m.device == author);
                            by.map(|m| m.verifier.clone())
                        };
                        match body {
                            Some(Body::Roster(_) | Body::Snapshot { .. }) => {
                                Some(state.admin_key.clone())
                            }
                            Some(Body::Changes { .. }) => member(),
                            // A phone that has just joined knows only the admin.
                            None => member().or_else(|| Some(state.admin_key.clone())),
                        }
                    })
                });
                if matches!(opened, Err(ShareError::Newer)) {
                    // What came before it is kept; the cursor stays here until this app is updated.
                    newer = true;
                    break;
                }
                state.cursor = state.cursor.max(sealed.seq);
                // Sealed before we joined, or not from a member: refused, nothing applied.
                let Ok(op) = opened else { continue };
                // The relay says whose token sent it; it must be who signed it. A known id is a replay.
                if op.author != sealed.sender || !state.seen.insert(op.id) {
                    continue;
                }
                if op.author == state.device {
                    state.sent(op.id);
                }
                let (changes, snapshot) = match op.body {
                    Body::Roster(roster) => {
                        if roster.version > state.roster.version {
                            state.roster = roster;
                        }
                        continue;
                    }
                    Body::Changes { changes } => (changes, false),
                    Body::Snapshot { changes } => (changes, true),
                };
                let from = Origin {
                    author: op.author,
                    seq: sealed.seq,
                    snapshot,
                };
                for change in changes {
                    Self::apply(&mut state, &mut objects, &mut audit, report, change, &from)?;
                }
            }
            // Records first, as for local changes.
            for record in &audit[known..] {
                let line = serde_json::to_string(record).map_err(|e| storage("audit.jsonl", &e))?;
                self.append_audit(&line)?;
            }
            self.save(&objects)?;
            self.put_state(&state)?;
            if newer {
                return Err(AppError::Family(ShareError::Newer));
            }
            // A relay that repeats itself must not keep the phone busy forever.
            if state.cursor == before {
                return Ok(page.epoch);
            }
        }
    }

    fn apply(
        state: &mut State,
        objects: &mut Vec<Envelope>,
        audit: &mut Vec<AuditEvent>,
        report: &mut SyncReport,
        change: Change,
        from: &Origin,
    ) -> Result<(), AppError> {
        let Origin {
            author,
            seq,
            snapshot,
        } = *from;
        let Object::Task(mut task) = change.task.object().clone() else {
            return Ok(());
        };
        let id = task.header.id;
        let before = objects.iter().find_map(|e| match e.object() {
            Object::Task(t) if t.header.id == id => Some(t.clone()),
            _ => None,
        });
        // The log is newer than a snapshot; a copy left over from before this phone came back is not.
        if snapshot && state.revs.contains_key(&id) {
            return Ok(());
        }
        // Only what is shared can be changed by others: never a personal note, whatever id a change carries.
        let shared = |t: &Task| is_item(t, spesa_area(objects)) || !t.assignees.is_empty();
        if task.header.circle != state.circle
            || !change.list_item && task.assignees.is_empty()
            || before
                .as_ref()
                .is_some_and(|t| !state.revs.contains_key(&id) && !shared(t))
        {
            return Ok(());
        }
        let mine = author == state.device;
        if !snapshot
            && state
                .revs
                .get(&id)
                .is_some_and(|r| r.author != author && change.base < r.seq)
        {
            report.conflicts.push(task.title.value.clone());
        }
        // A snapshot carries the state the admin had seen, not a new one.
        let seq = if snapshot { change.base } else { seq };
        state.revs.insert(id, Rev { seq, author });
        // An echo of our own change that we have already changed again: the newer state is still queued.
        let superseded = state.outbox.iter().any(|c| task_id(c) == Some(id));
        if change.list_item {
            let area = Self::area_in(objects)?;
            if let Some(filed) = task.header.area.as_mut() {
                filed.value = area;
            }
        }
        if !mine {
            // Done once: a task that repeats stays open for its next time.
            let done_once = task.repeat.is_some()
                && change
                    .events
                    .iter()
                    .any(|e| e.kind == ShareEventKind::Completed);
            let news = News {
                before: before.as_ref(),
                list_item: change.list_item,
                snapshot,
                closed: !snapshot && !superseded && (task.status != TaskStatus::Open || done_once),
            };
            tell(state, audit, report, &task, author, &news);
        }
        for source in change.sources {
            let Object::Source(s) = source.object() else {
                continue;
            };
            let known = objects
                .iter()
                .any(|e| matches!(e.object(), Object::Source(o) if o.id == s.id));
            if !known {
                objects.push(source);
            }
        }
        if !superseded {
            let stored = envelope(Object::Task(task.clone()))?;
            match objects
                .iter()
                .position(|e| matches!(e.object(), Object::Task(t) if t.header.id == id))
            {
                Some(i) => objects[i] = stored,
                None => objects.push(stored),
            }
        }
        // Who did it is who signed it; only the admin's snapshot speaks for others.
        let signer = state
            .roster
            .members
            .iter()
            .find(|m| m.device == author)
            .map(|m| m.principal);
        for mut event in change.events {
            if let (false, Some(principal)) = (snapshot, signer) {
                event.actor = principal;
            }
            let version = op_of(event.kind).policy_version();
            let recorded = audit.iter().any(|a| {
                *a.action() == id && a.at() == event.at && a.policy_version().as_str() == version
            });
            if !recorded {
                audit.push(shared_record(&task, &event)?);
            }
        }
        Ok(())
    }

    /// Sends roster, snapshot and queued changes. Returns whether anything was sent.
    fn push(&self, epoch: u64) -> Result<bool, AppError> {
        self.queue_existing()?;
        self.reconcile(epoch)?;
        let state = self.state()?.ok_or_else(no_family)?;
        // Sealing needs the membership the relay enforces; if the admin has not published it yet, wait.
        if state.me().is_none() || state.roster.version != epoch {
            return Ok(false);
        }
        let keys = state.keys()?;
        let relay = state.relay()?;
        let seal_and_push = |id: Uuid, body: Body| -> Result<u64, AppError> {
            let op = SharedOp {
                version: PROTOCOL,
                id,
                circle: state.circle,
                author: state.device,
                body,
            };
            regia_share::seal(&keys, &op, &state.roster.members)
                .and_then(|sealed| relay.push(epoch, &sealed))
                .map_err(AppError::Family)
        };
        let mut sent = false;
        if state.publish_roster {
            seal_and_push(Uuid::now_v7(), Body::Roster(state.roster.clone()))?;
            let snapshot = {
                let _lock = self.lock()?;
                self.snapshot(&state)?
            };
            for chunk in snapshot.chunks(CHUNK) {
                let changes = chunk.to_vec();
                seal_and_push(Uuid::now_v7(), Body::Snapshot { changes })?;
            }
            self.edit_state(|s| s.publish_roster = s.roster.version != epoch)?;
            sent = true;
        }
        while let Some((id, changes)) = self.next_to_send()? {
            seal_and_push(id, Body::Changes { changes })?;
            self.edit_state(|s| s.sent(id))?;
            sent = true;
        }
        Ok(sent)
    }

    /// The changes to send next and the id they travel with, the same at every attempt.
    fn next_to_send(&self) -> Result<Option<(Uuid, Vec<Change>)>, AppError> {
        let _lock = self.lock()?;
        let mut state = self.state()?.ok_or_else(no_family)?;
        if state.outbox.is_empty() {
            return Ok(None);
        }
        let sending = match state.sending {
            Some(s) => s,
            None => {
                let s = Sending {
                    id: Uuid::now_v7(),
                    count: state.outbox.len().min(CHUNK),
                };
                state.sending = Some(s);
                self.put_state(&state)?;
                s
            }
        };
        state.outbox.truncate(sending.count);
        Ok(Some((sending.id, state.outbox)))
    }

    /// The relay did something whose answer the admin never got: the member list is brought back in line with it.
    /// A device approved but unknown here is removed, and joins again with a new invite.
    fn reconcile(&self, epoch: u64) -> Result<(), AppError> {
        let state = self.state()?.ok_or_else(no_family)?;
        if !state.is_admin() || state.roster.version == epoch {
            return Ok(());
        }
        let relay = state.relay()?;
        let active = relay.devices().map_err(AppError::Family)?;
        let mut version = epoch;
        for device in &active {
            if !state.roster.members.iter().any(|m| m.device == *device) {
                version = relay.remove(*device).map_err(AppError::Family)?;
            }
        }
        self.edit_state(|s| {
            s.roster.members.retain(|m| active.contains(&m.device));
            s.roster.version = version;
            s.publish_roster = true;
        })
    }

    /// The shared state: every list item and assigned task, closed ones too, so that a phone coming back learns
    /// what happened while it was away. `ponytail:` grows with the history; drop old cancelled items if it matters.
    fn snapshot(&self, state: &State) -> Result<Vec<Change>, AppError> {
        let objects = self.load()?;
        let audit = self.audit()?;
        let spesa = spesa_area(&objects);
        objects
            .iter()
            .filter_map(|e| match e.object() {
                Object::Task(t) => Some(t),
                _ => None,
            })
            .filter_map(|t| {
                let list_item = is_item(t, spesa);
                (list_item || !t.assignees.is_empty()).then(|| {
                    let events = events_of(&audit, t.header.id);
                    change_of(state, &objects, t, list_item, events)
                })
            })
            .collect()
    }

    /// A newcomer's own list and purchase history, queued once the admin has approved the device.
    fn queue_existing(&self) -> Result<(), AppError> {
        let _lock = self.lock()?;
        let Some(mut state) = self.state()? else {
            return Ok(());
        };
        if !state.publish_existing || state.me().is_none() {
            return Ok(());
        }
        // What already belongs to this family came from it: a phone that left and came back must not send its old
        // copies over what happened meanwhile.
        let shared_before: BTreeSet<ObjectId> = self
            .load()?
            .iter()
            .filter_map(|e| match e.object() {
                Object::Task(t) if t.header.circle == state.circle => Some(t.header.id),
                _ => None,
            })
            .collect();
        let mine: Vec<Change> = self
            .snapshot(&state)?
            .into_iter()
            .filter(|c| {
                task_id(c)
                    .is_some_and(|id| !state.revs.contains_key(&id) && !shared_before.contains(&id))
            })
            .collect();
        state.outbox.extend(mine);
        state.publish_existing = false;
        self.put_state(&state)
    }

    /// Queues a change of a shared task. Called under the store lock, by every local mutation.
    pub(crate) fn share(
        &self,
        objects: &[Envelope],
        task: &Task,
        kind: Option<ShareEventKind>,
        at: OffsetDateTime,
    ) -> Result<(), AppError> {
        let Some(mut state) = self.state()? else {
            return Ok(());
        };
        let list_item = is_item(task, spesa_area(objects));
        let shared = list_item || !task.assignees.is_empty();
        // Before approval nothing is queued: `queue_existing` sends the state as it is by then.
        if !shared || state.publish_existing {
            return Ok(());
        }
        let events = kind
            .map(|kind| ShareEvent {
                kind,
                at: Timestamp(at),
                actor: self.me,
            })
            .into_iter()
            .collect();
        let change = change_of(&state, objects, task, list_item, events)?;
        state.outbox.push(change);
        self.put_state(&state)
    }

    /// Names on assigned notes, and whether each is this person's.
    pub(crate) fn label(&self, objects: &[Envelope], notes: &mut [Note]) -> Result<(), AppError> {
        let Some(state) = self.state()? else {
            return Ok(());
        };
        let me = state.me().map(|m| m.person);
        for n in notes {
            let assignee = objects.iter().find_map(|e| match e.object() {
                Object::Task(t) if t.header.id.to_string() == n.id => t.assignees.first(),
                _ => None,
            });
            if let Some(a) = assignee {
                n.mine = Some(a.value) == me;
                n.assigned_to = state
                    .roster
                    .members
                    .iter()
                    .find(|m| m.person == a.value)
                    .map(|m| m.name.clone());
            }
        }
        Ok(())
    }

    fn state(&self) -> Result<Option<State>, AppError> {
        match fs::read_to_string(self.dir.join(FAMILY)) {
            Ok(s) => serde_json::from_str(&s)
                .map(Some)
                .map_err(|_| AppError::Corrupt {
                    file: FAMILY,
                    line: 1,
                }),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(storage(FAMILY, &e)),
        }
    }

    fn put_state(&self, state: &State) -> Result<(), AppError> {
        let json = serde_json::to_string(state).map_err(|e| storage(FAMILY, &e))?;
        write_atomic(&self.dir.join(FAMILY), &json)
    }

    fn edit_state(&self, change: impl FnOnce(&mut State)) -> Result<(), AppError> {
        let _lock = self.lock()?;
        let mut state = self.state()?.ok_or_else(no_family)?;
        change(&mut state);
        self.put_state(&state)
    }

    fn admin_state(&self) -> Result<State, AppError> {
        let state = self.state()?.ok_or_else(no_family)?;
        if state.is_admin() {
            Ok(state)
        } else {
            Err(AppError::Family(ShareError::Invalid(
                "request: only the family admin can do this",
            )))
        }
    }

    fn require_no_family(&self) -> Result<(), AppError> {
        if self.state()?.is_some() {
            return Err(AppError::Family(ShareError::Invalid(
                "request: this phone already has a family",
            )));
        }
        Ok(())
    }
}

/// How a change from another member meets what this phone had.
struct News<'a> {
    before: Option<&'a Task>,
    list_item: bool,
    snapshot: bool,
    closed: bool,
}

/// What another member's change is worth telling this phone's person.
fn tell(
    state: &State,
    audit: &[AuditEvent],
    report: &mut SyncReport,
    task: &Task,
    author: DeviceId,
    news: &News<'_>,
) {
    let Some(me) = state.me() else { return };
    let is_mine = |t: &Task| t.assignees.iter().any(|a| a.value == me.person);
    if task.status == TaskStatus::Open {
        if news.list_item && news.before.is_none() && !news.snapshot {
            report.added.push(Added {
                text: task.title.value.clone(),
                by: state.name_of(author),
            });
        }
        if is_mine(task) && !news.before.is_some_and(is_mine) {
            report.assigned.push(note(task));
        }
    }
    if !news.closed {
        return;
    }
    // The first confirmation is the request; a later one only moves its time.
    let asked_by_me = audit
        .iter()
        .find(|a| {
            *a.action() == task.header.id
                && a.policy_version().as_str() == Op::Confirm.policy_version()
        })
        .is_some_and(|a| *a.actor() == me.principal);
    let was_open = news.before.is_some_and(|t| t.status == TaskStatus::Open);
    if was_open && asked_by_me && !is_mine(task) && !news.list_item {
        report.closed.push(Closed {
            text: task.title.value.clone(),
            by: state.name_of(author),
            done: task.status != TaskStatus::Cancelled,
        });
    }
}

fn no_family() -> AppError {
    AppError::Family(ShareError::Invalid("request: there is no family yet"))
}

fn member_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 30 {
        return Err(AppError::Family(ShareError::Invalid(
            "name (1 to 30 characters)",
        )));
    }
    Ok(name.to_owned())
}

fn task_id(change: &Change) -> Option<ObjectId> {
    match change.task.object() {
        Object::Task(t) => Some(t.header.id),
        _ => None,
    }
}

/// The shared copy: family circle, end-to-end encrypted, with its sources.
fn change_of(
    state: &State,
    objects: &[Envelope],
    task: &Task,
    list_item: bool,
    events: Vec<ShareEvent>,
) -> Result<Change, AppError> {
    let mut shared = task.clone();
    shared.header.circle = state.circle;
    let mut sources = vec![];
    for r in task.header.provenance.sources() {
        let source = objects.iter().find_map(|e| match e.object() {
            Object::Source(s) if s.id == r.source => Some(s.clone()),
            _ => None,
        });
        if let Some(source) = source {
            sources.push(envelope(Object::Source(Source {
                circle: state.circle,
                ..source
            }))?);
        }
    }
    Ok(Change {
        base: state.revs.get(&task.header.id).map_or(0, |r| r.seq),
        task: envelope(Object::Task(shared))?,
        sources,
        list_item,
        events,
    })
}

/// The event the others record. None for a reopened, corrected or repeating task: they get its new state, and a phone with an
/// older app, which knows no such event, can still read the change.
pub(crate) const fn kind_of(op: Op) -> Option<ShareEventKind> {
    Some(match op {
        Op::Confirm => ShareEventKind::Confirmed,
        Op::Cancel => ShareEventKind::Cancelled,
        Op::Complete => ShareEventKind::Completed,
        Op::Bought => ShareEventKind::Bought,
        Op::File | Op::Add | Op::Accept => ShareEventKind::Added,
        Op::Skip => ShareEventKind::Skipped,
        Op::Reopen | Op::Edit | Op::Repeat => return None,
    })
}

const fn op_of(kind: ShareEventKind) -> Op {
    match kind {
        ShareEventKind::Added => Op::Add,
        ShareEventKind::Bought => Op::Bought,
        ShareEventKind::Skipped => Op::Skip,
        ShareEventKind::Completed => Op::Complete,
        ShareEventKind::Cancelled => Op::Cancel,
        ShareEventKind::Confirmed => Op::Confirm,
    }
}

/// The history of one task, for a device that does not have it.
fn events_of(audit: &[AuditEvent], id: ObjectId) -> Vec<ShareEvent> {
    audit
        .iter()
        .filter(|a| *a.action() == id)
        .filter_map(|a| {
            let kind = [
                Op::Confirm,
                Op::Cancel,
                Op::Complete,
                Op::Bought,
                Op::Add,
                Op::Skip,
            ]
            .into_iter()
            .find(|op| op.policy_version() == a.policy_version().as_str())
            .and_then(kind_of)?;
            Some(ShareEvent {
                kind,
                at: a.at(),
                actor: *a.actor(),
            })
        })
        .collect()
}

/// The content-free audit record of what another member did.
fn shared_record(task: &Task, event: &ShareEvent) -> Result<AuditEvent, AppError> {
    let actor = event.actor;
    AuditEvent::new(AuditRecord {
        at: event.at,
        actor,
        action: task.header.id,
        target_circle: task.header.circle,
        decision: AuditDecision::Allow,
        approver: Some(actor),
        policy_version: PolicyVersion::new(op_of(event.kind).policy_version())
            .map_err(|e| AppError::Storage(e.to_string()))?,
        result: AuditResult::Succeeded,
        source_refs: task.title.provenance.sources().cloned().collect(),
    })
    .map_err(|e| AppError::Storage(e.to_string()))
}
