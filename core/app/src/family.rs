//! MVP-3: the family circle (owner decision 2026-12-14, ADR-003 and ADR-004 trials).
//!
//! Shared: open shopping items, and tasks assigned to a member. Personal notes never leave the device. The device
//! store stays the truth; a shared change is also queued, in the same transaction, and sent by [`App::sync`], which
//! applies everything in relay order. A change made on top of a state someone else has replaced is applied and reported.
//! The network is never used inside a transaction.

use regia_domain::{
    AuditDecision, AuditEvent, AuditRecord, AuditResult, CircleId, DeviceId, Object, ObjectId,
    PersonId, PolicyVersion, PrincipalId, Source, Task, TaskStatus, Timestamp,
    capture::reminder_due,
};
use regia_share::{
    Active, Body, Change, DeviceKeys, Invite, JoinRequest, Member, Op as SharedOp, PROTOCOL, Relay,
    Roster, ShareError, ShareEvent, ShareEventKind, random_secret, secret_hash, verification_code,
};
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    App, AppError, FAMILY, Note, Op, chosen, envelope, is_item, is_shared, lock, moved, note,
    store::Tx,
};

const SYNC_LOCK: &str = ".sync-lock";
/// Changes per operation, so that a snapshot stays well under the relay's request limit.
const CHUNK: usize = 50;
/// How often a manager publishes the whole state, so that the relay can forget the old operations.
const REPUBLISH: Duration = Duration::days(30);
/// How long a manager waits for the other to publish a change of membership before repairing it.
const PATIENCE: Duration = Duration::hours(1);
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
    /// Whether it manages the family.
    pub admin: bool,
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

/// An appointment another member made or moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPlan {
    /// The appointment as it is now.
    pub note: Note,
    /// Who did it.
    pub by: String,
    /// It was already known, at another time.
    pub moved: bool,
}

/// What a sync brought.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncReport {
    /// Items other people put on the list.
    pub added: Vec<Added>,
    /// Reminders newly assigned to this phone's person.
    pub assigned: Vec<Note>,
    /// Appointments other people made or moved, still to come.
    pub planned: Vec<NewPlan>,
    /// Reminders this phone's person gave to someone, and appointments, that another member closed.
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

/// Everything about the family but what was seen of its objects. It holds this device's private keys.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    relay: String,
    circle: CircleId,
    token: String,
    device: DeviceId,
    keys: String,
    /// The key in the invite, or this phone's own: believed until a member list says who manages the family.
    admin_key: String,
    /// Pairing secrets of the invites not yet used (admin only).
    invites: Vec<String>,
    roster: Roster,
    cursor: u64,
    outbox: Vec<Change>,
    #[serde(default)]
    sending: Option<Sending>,
    /// The admin changed the membership and has not sent roster and snapshot yet.
    publish_roster: bool,
    /// When this phone last published the whole state.
    #[serde(default, with = "time::serde::rfc3339::option")]
    published: Option<OffsetDateTime>,
    /// Since when the relay's membership is not the one of the member list, changed by the other manager.
    #[serde(default, with = "time::serde::rfc3339::option")]
    unsettled: Option<OffsetDateTime>,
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

    /// The keys of who manages the family, as the last accepted member list says; before any, the one in the invite.
    fn admins(&self) -> Vec<&str> {
        let listed: Vec<&str> = self
            .roster
            .members
            .iter()
            .filter(|m| m.admin)
            .map(|m| m.verifier.as_str())
            .collect();
        if listed.is_empty() {
            vec![&self.admin_key]
        } else {
            listed
        }
    }

    fn is_admin(&self) -> bool {
        self.keys()
            .is_ok_and(|k| self.admins().contains(&k.verifier().as_str()))
    }

    /// The key a member list or a snapshot by `author` must be signed with, or None for who does not manage the family.
    fn admin_key_of(&self, author: DeviceId) -> Option<String> {
        let known = self.roster.members.iter().find(|m| m.device == author);
        match known {
            Some(m) => self
                .admins()
                .contains(&m.verifier.as_str())
                .then(|| m.verifier.clone()),
            // A phone that has just joined knows nobody yet.
            None => self
                .roster
                .members
                .is_empty()
                .then(|| self.admin_key.clone()),
        }
    }

    /// Writes the managers in the member list, which did not say them before there could be two.
    fn name_admins(&mut self) {
        let admins: Vec<String> = self.admins().into_iter().map(str::to_owned).collect();
        for m in &mut self.roster.members {
            m.admin = admins.contains(&m.verifier);
        }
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

    /// The device of another member, by id.
    fn other(&self, device: &str) -> Result<DeviceId, AppError> {
        self.roster
            .members
            .iter()
            .find(|m| m.device.to_string() == device && m.device != self.device)
            .map(|m| m.device)
            .ok_or(AppError::NotFound)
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
        let Some(state) = state(&self.store.read()?)? else {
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
                    admin: state.admins().contains(&m.verifier.as_str()),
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
            admin: true,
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
            outbox: vec![],
            sending: None,
            publish_roster: false,
            published: None,
            unsettled: None,
            publish_existing: false,
            removed: false,
            last_sync: None,
        };
        self.found(&state)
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
            // Who invites is who the newcomer hears from first, whoever founded the family.
            admin: state.keys()?.verifier(),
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
            outbox: vec![],
            sending: None,
            publish_roster: false,
            published: None,
            unsettled: None,
            publish_existing: true,
            removed: false,
            last_sync: None,
        };
        self.found(&state)?;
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
        let state = self.latest(now)?;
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
        let mut epoch = state.roster.version;
        if let Some(old) = &replaced {
            epoch = relay.remove(old.device, epoch).map_err(AppError::Family)?;
        }
        let epoch = relay
            .activate(request.device, epoch)
            .map_err(AppError::Family)?;
        let member = Member {
            device: request.device,
            principal: request.principal,
            person: replaced.as_ref().map_or_else(PersonId::new, |m| m.person),
            name,
            recipient: request.recipient,
            verifier: request.verifier,
            admin: false,
        };
        self.edit_state(|s| {
            s.name_admins();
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
        let state = self.latest(now)?;
        let id = state.other(device)?;
        let epoch = state
            .relay()?
            .remove(id, state.roster.version)
            .map_err(AppError::Family)?;
        self.edit_state(|s| {
            s.name_admins();
            s.roster.members.retain(|m| m.device != id);
            s.roster.version = epoch;
            s.publish_roster = true;
        })?;
        let _ = self.sync(now);
        Ok(())
    }

    /// Admin: lets another member manage the family too, or no longer. At most two do.
    ///
    /// # Errors
    ///
    /// [`AppError::NotFound`], or [`AppError::Family`]: this phone does not manage the family, two already do, or the
    /// other manager changed something meanwhile.
    pub fn manage_member(
        &self,
        device: &str,
        admin: bool,
        now: OffsetDateTime,
    ) -> Result<(), AppError> {
        let state = self.latest(now)?;
        let id = state.other(device)?;
        let epoch = state
            .relay()?
            .manage(id, admin, state.roster.version)
            .map_err(AppError::Family)?;
        self.edit_state(|s| {
            s.name_admins();
            for m in s.roster.members.iter_mut().filter(|m| m.device == id) {
                m.admin = admin;
            }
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
        let tx = self.store.write()?;
        tx.forget_family()?;
        tx.commit()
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
        let person = self.member(person)?;
        self.update(id, now, Op::Confirm, |task| {
            let mut confirmed = moved(task, due)?;
            reminder_due(&confirmed, None, Timestamp(now))?;
            confirmed.assignees = vec![chosen(person)?];
            Ok(confirmed)
        })
    }

    /// The members of this phone's family.
    pub(crate) fn members(&self) -> Result<Vec<Member>, AppError> {
        Ok(self.current()?.roster.members)
    }

    pub(crate) fn member(&self, person: &str) -> Result<PersonId, AppError> {
        self.members()?
            .iter()
            .find(|m| m.person.to_string() == person)
            .map(|m| m.person)
            .ok_or(AppError::Family(ShareError::Invalid("member")))
    }

    /// Sends the queued changes and applies everything new, in relay order. Without a family it does nothing.
    ///
    /// # Errors
    ///
    /// [`AppError::Family`] when the relay cannot be reached; nothing queued is lost.
    pub fn sync(&self, now: OffsetDateTime) -> Result<SyncReport, AppError> {
        let mut report = SyncReport::default();
        if state(&self.store.read()?)?.is_none() {
            return Ok(report);
        }
        // One sync at a time, across the app and its background task; no transaction is open on the network.
        let _lock = lock(&self.dir.join(SYNC_LOCK))?;
        match self.exchange(&mut report, now) {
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

    fn exchange(&self, report: &mut SyncReport, now: OffsetDateTime) -> Result<(), AppError> {
        let membership = self.pull(report)?;
        if self.push(membership, now)? {
            self.pull(report)?;
        }
        Ok(())
    }

    /// Applies every operation after the cursor. Returns the relay's membership epoch and who changed it last.
    fn pull(&self, report: &mut SyncReport) -> Result<(u64, Option<DeviceId>), AppError> {
        loop {
            let state = self.current()?;
            let page = state
                .relay()?
                .pull(state.cursor)
                .map_err(AppError::Family)?;
            if page.ops.is_empty() {
                return Ok((page.epoch, page.changed_by));
            }
            let keys = state.keys()?;
            let tx = self.store.write()?;
            let mut state = stored(&tx)?;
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
                                state.admin_key_of(author)
                            }
                            Some(Body::Changes { .. }) => member(),
                            None => member().or_else(|| state.admin_key_of(author)),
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
                if op.author != sealed.sender || !tx.first_seen(op.id)? {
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
                    Body::Snapshot { changes, gone } => {
                        for id in gone {
                            // Only what was shared: never a personal note, whatever id is named.
                            if let Some(t) = tx.task(id)?
                                && is_shared(&t, tx.spesa()?)
                                && t.header.circle == state.circle
                            {
                                tx.forget(&t)?;
                            }
                            tx.set_gone(id)?;
                        }
                        (changes, true)
                    }
                };
                let from = Origin {
                    author: op.author,
                    seq: sealed.seq,
                    snapshot,
                };
                for change in changes {
                    Self::apply(&tx, &state, report, change, &from)?;
                }
            }
            tx.set_meta(FAMILY, &state)?;
            tx.commit()?;
            if newer {
                return Err(AppError::Family(ShareError::Newer));
            }
            // A relay that repeats itself must not keep the phone busy forever.
            if state.cursor == before {
                return Ok((page.epoch, page.changed_by));
            }
        }
    }

    fn apply(
        tx: &Tx<'_>,
        state: &State,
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
        let before = tx.task(id)?;
        let rev = tx.rev(id)?;
        // A snapshot replaces the operations before it, for a phone that was away: only where it is newer.
        if snapshot && rev.is_some_and(|(seen, _)| seen >= change.base) || tx.is_gone(id)? {
            return Ok(());
        }
        // Only what is shared can be changed by others: never a personal note, whatever id a change carries.
        let spesa = tx.spesa()?;
        if task.header.circle != state.circle
            || !change.list_item && !is_shared(&task, None)
            || before
                .as_ref()
                .is_some_and(|t| rev.is_none() && !is_shared(t, spesa))
        {
            return Ok(());
        }
        let mine = author == state.device;
        if !snapshot && rev.is_some_and(|(seen, by)| by != author && change.base < seen) {
            report.conflicts.push(task.title.value.clone());
        }
        // A snapshot carries the state the admin had seen, not a new one.
        let seq = if snapshot { change.base } else { seq };
        tx.set_rev(&id.to_string(), seq, &author.to_string())?;
        // An echo of our own change that we have already changed again: the newer state is still queued.
        let superseded = state.outbox.iter().any(|c| task_id(c) == Some(id));
        if change.list_item {
            let area = tx.spesa_or_new()?;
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
            tell(tx, state, report, &task, author, &news)?;
        }
        for source in change.sources {
            let Object::Source(s) = source.object() else {
                continue;
            };
            if tx.source(s.id)?.is_none() {
                tx.put_envelope(&source)?;
            }
        }
        if !superseded {
            tx.put(Object::Task(task.clone()))?;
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
            let recorded = tx
                .audit_of(id)?
                .iter()
                .any(|a| a.at() == event.at && a.policy_version().as_str() == version);
            if !recorded {
                tx.add_audit(&shared_record(&task, &event)?)?;
            }
        }
        Ok(())
    }

    /// Sends roster, snapshot and queued changes. Returns whether anything was sent.
    fn push(
        &self,
        (epoch, by): (u64, Option<DeviceId>),
        now: OffsetDateTime,
    ) -> Result<bool, AppError> {
        self.queue_existing()?;
        self.reconcile(epoch, by, now)?;
        let state = self.current()?;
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
        let old = state.published.is_some_and(|at| now - at > REPUBLISH);
        if state.publish_roster || state.is_admin() && old {
            let first = seal_and_push(Uuid::now_v7(), Body::Roster(state.roster.clone()))?;
            let (snapshot, gone) = {
                let tx = self.store.read()?;
                (snapshot(&tx, &state)?, tx.gone()?)
            };
            for ids in gone.chunks(CHUNK * CHUNK) {
                let gone = ids.to_vec();
                let changes = vec![];
                seal_and_push(Uuid::now_v7(), Body::Snapshot { changes, gone })?;
            }
            for chunk in snapshot.chunks(CHUNK) {
                let changes = chunk.to_vec();
                let gone = vec![];
                seal_and_push(Uuid::now_v7(), Body::Snapshot { changes, gone })?;
            }
            // Everything before is in what was just sent. If this is lost, the next publication says it again.
            let _ = relay.prune(first);
            self.edit_state(|s| {
                s.publish_roster = s.roster.version != epoch;
                s.published = Some(now);
            })?;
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
        let tx = self.store.write()?;
        let mut state = stored(&tx)?;
        if state.outbox.is_empty() {
            return Ok(None);
        }
        let sending = if let Some(s) = state.sending {
            s
        } else {
            let s = Sending {
                id: Uuid::now_v7(),
                count: state.outbox.len().min(CHUNK),
            };
            state.sending = Some(s);
            tx.set_meta(FAMILY, &state)?;
            tx.commit()?;
            s
        };
        state.outbox.truncate(sending.count);
        Ok(Some((sending.id, state.outbox)))
    }

    /// The relay did something whose answer the admin never got: the member list is brought back in line with it.
    /// A device approved but unknown here is removed, and joins again with a new invite. A change by the other manager
    /// is theirs to publish: this phone steps in only when it does not come.
    fn reconcile(
        &self,
        epoch: u64,
        by: Option<DeviceId>,
        now: OffsetDateTime,
    ) -> Result<(), AppError> {
        let state = self.current()?;
        if !state.is_admin() {
            return Ok(());
        }
        if state.roster.version == epoch {
            if state.unsettled.is_some() {
                self.edit_state(|s| s.unsettled = None)?;
            }
            return Ok(());
        }
        let theirs = by.is_some_and(|d| {
            d != state.device
                && state
                    .roster
                    .members
                    .iter()
                    .any(|m| m.device == d && m.admin)
        });
        if theirs && state.unsettled.is_none_or(|since| now - since < PATIENCE) {
            if state.unsettled.is_none() {
                self.edit_state(|s| s.unsettled = Some(now))?;
            }
            return Ok(());
        }
        let relay = state.relay()?;
        let active = relay.devices().map_err(AppError::Family)?;
        let mut version = epoch;
        for Active { device, .. } in &active {
            if !state.roster.members.iter().any(|m| m.device == *device) {
                version = relay.remove(*device, version).map_err(AppError::Family)?;
            }
        }
        self.edit_state(|s| {
            s.unsettled = None;
            s.roster
                .members
                .retain(|m| active.iter().any(|a| a.device == m.device));
            for m in &mut s.roster.members {
                m.admin = active.iter().any(|a| a.device == m.device && a.admin);
            }
            s.roster.version = version;
            s.publish_roster = true;
        })
    }

    /// A newcomer's own list and purchase history, queued once the admin has approved the device.
    fn queue_existing(&self) -> Result<(), AppError> {
        let tx = self.store.write()?;
        let Some(mut state) = state(&tx)? else {
            return Ok(());
        };
        if !state.publish_existing || state.me().is_none() {
            return Ok(());
        }
        // What already belongs to this family came from it: a phone that left and came back must not send its old
        // copies over what happened meanwhile.
        let mut mine = Vec::new();
        for task in tx.tasks("shared = 1", &[])? {
            if task.header.circle != state.circle && tx.rev(task.header.id)?.is_none() {
                mine.push(whole(&tx, &state, &task)?);
            }
        }
        state.outbox.extend(mine);
        state.publish_existing = false;
        tx.set_meta(FAMILY, &state)?;
        tx.commit()
    }

    /// Queues a change of a shared task by `me`, in the transaction that makes it.
    pub(crate) fn share(
        tx: &Tx<'_>,
        task: &Task,
        kind: Option<ShareEventKind>,
        at: OffsetDateTime,
        me: PrincipalId,
    ) -> Result<(), AppError> {
        let Some(mut state) = state(tx)? else {
            return Ok(());
        };
        let list_item = is_item(task, tx.spesa()?);
        // Before approval nothing is queued: `queue_existing` sends the state as it is by then.
        if !is_shared(task, None) && !list_item || state.publish_existing {
            return Ok(());
        }
        let events = kind
            .map(|kind| ShareEvent {
                kind,
                at: Timestamp(at),
                actor: me,
            })
            .into_iter()
            .collect();
        let change = change_of(tx, &state, task, list_item, events)?;
        state.outbox.push(change);
        tx.set_meta(FAMILY, &state)
    }

    /// Tasks as the app shows them, with the name of who has each and whether it is this person.
    pub(crate) fn notes_of(tx: &Tx<'_>, tasks: &[Task]) -> Result<Vec<Note>, AppError> {
        let mut notes: Vec<Note> = tasks.iter().map(note).collect();
        let Some(state) = state(tx)? else {
            return Ok(notes);
        };
        let me = state.me().map(|m| m.person);
        for (n, t) in notes.iter_mut().zip(tasks) {
            if let Some(a) = t.assignees.first() {
                n.mine = Some(a.value) == me;
                let who = state.roster.members.iter().find(|m| m.person == a.value);
                n.assigned_to = who.map(|m| m.name.clone());
            }
        }
        Ok(notes)
    }

    /// Stores a family just created or joined.
    fn found(&self, state: &State) -> Result<(), AppError> {
        let tx = self.store.write()?;
        tx.forget_family()?;
        tx.set_meta(FAMILY, state)?;
        tx.commit()
    }

    /// The family as it is now, for a phone that has one.
    fn current(&self) -> Result<State, AppError> {
        stored(&self.store.read()?)
    }

    fn edit_state(&self, change: impl FnOnce(&mut State)) -> Result<(), AppError> {
        let tx = self.store.write()?;
        let mut state = stored(&tx)?;
        change(&mut state);
        tx.set_meta(FAMILY, &state)?;
        tx.commit()
    }

    /// The family after a sync, for a change of membership: it must be decided on the latest one.
    fn latest(&self, now: OffsetDateTime) -> Result<State, AppError> {
        self.admin_state()?;
        self.sync(now)?;
        self.admin_state()
    }

    fn admin_state(&self) -> Result<State, AppError> {
        let state = self.current()?;
        if state.is_admin() {
            Ok(state)
        } else {
            Err(AppError::Family(ShareError::Invalid(
                "request: only the family admin can do this",
            )))
        }
    }

    fn require_no_family(&self) -> Result<(), AppError> {
        if state(&self.store.read()?)?.is_some() {
            return Err(AppError::Family(ShareError::Invalid(
                "request: this phone already has a family",
            )));
        }
        Ok(())
    }
}

fn state(tx: &Tx<'_>) -> Result<Option<State>, AppError> {
    tx.meta(FAMILY)
}

/// The family of a phone that has one.
fn stored(tx: &Tx<'_>) -> Result<State, AppError> {
    state(tx)?.ok_or_else(no_family)
}

/// Whether the stored family can be read.
pub(crate) fn check(tx: &Tx<'_>) -> Result<(), AppError> {
    state(tx).map(|_| ())
}

/// The shared state: every list item and assigned task, closed ones too, so that a phone coming back learns what
/// happened while it was away. `ponytail:` grows with the history; drop old cancelled items if it matters.
fn snapshot(tx: &Tx<'_>, state: &State) -> Result<Vec<Change>, AppError> {
    let tasks = tx.tasks("shared = 1", &[])?;
    tasks.iter().map(|t| whole(tx, state, t)).collect()
}

/// A shared task with its history, for a device that does not have it.
fn whole(tx: &Tx<'_>, state: &State, task: &Task) -> Result<Change, AppError> {
    let events = events_of(&tx.audit_of(task.header.id)?);
    change_of(tx, state, task, is_item(task, tx.spesa()?), events)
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
    tx: &Tx<'_>,
    state: &State,
    report: &mut SyncReport,
    task: &Task,
    author: DeviceId,
    news: &News<'_>,
) -> Result<(), AppError> {
    let Some(me) = state.me() else { return Ok(()) };
    let is_mine = |t: &Task| t.assignees.iter().any(|a| a.value == me.person);
    if task.status == TaskStatus::Open {
        if news.list_item && news.before.is_none() && !news.snapshot {
            report.added.push(Added {
                text: task.title.value.clone(),
                by: state.name_of(author),
            });
        }
        if task.appointment.is_some() {
            let due = |t: &Task| t.due.as_ref().map(|d| d.value);
            let known = news.before.filter(|t| t.status == TaskStatus::Open);
            let moved = known.is_some_and(|t| due(t) != due(task));
            if (known.is_none() || moved) && !news.snapshot {
                report.planned.push(NewPlan {
                    note: note(task),
                    by: state.name_of(author),
                    moved,
                });
            }
        } else if is_mine(task) && !news.before.is_some_and(is_mine) {
            report.assigned.push(note(task));
        }
    }
    if !news.closed {
        return Ok(());
    }
    // The first confirmation is the request; a later one only moves its time.
    let asked_by_me = tx
        .audit_of(task.header.id)?
        .iter()
        .find(|a| a.policy_version().as_str() == Op::Confirm.policy_version())
        .is_some_and(|a| *a.actor() == me.principal);
    let was_open = news.before.is_some_and(|t| t.status == TaskStatus::Open);
    let appointment = task.appointment.is_some();
    if was_open && (asked_by_me && !is_mine(task) || appointment) && !news.list_item {
        report.closed.push(Closed {
            text: task.title.value.clone(),
            by: state.name_of(author),
            done: task.status != TaskStatus::Cancelled,
        });
    }
    Ok(())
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
    tx: &Tx<'_>,
    state: &State,
    task: &Task,
    list_item: bool,
    events: Vec<ShareEvent>,
) -> Result<Change, AppError> {
    let mut shared = task.clone();
    shared.header.circle = state.circle;
    let mut sources = vec![];
    for r in task.header.provenance.sources() {
        if let Some(source) = tx.source(r.source)? {
            sources.push(envelope(Object::Source(Source {
                circle: state.circle,
                ..source
            }))?);
        }
    }
    Ok(Change {
        base: tx.rev(task.header.id)?.map_or(0, |(seq, _)| seq),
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
        Op::Reopen | Op::Edit | Op::Repeat | Op::Notices => return None,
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

/// The history in the audit of one task, for a device that does not have it.
fn events_of(audit: &[AuditEvent]) -> Vec<ShareEvent> {
    audit
        .iter()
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
