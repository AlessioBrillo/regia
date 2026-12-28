//! C ABI of [`regia_app`] for the MVP-1 Flutter client (ADR-012 trial).
//!
//! One call, JSON in and JSON out: `regia_call(request) -> response`, and `regia_free(response)`. The logic is in
//! the safe [`handle`]; `unsafe` is allowed on the two `extern "C"` functions only. No code generator: Dart reads
//! the two symbols with `dart:ffi`.
//!
//! Request: `{"op": "open" | "capture" | "confirm" | "cancel" | "complete" | "notes" | "reminders" | "list" |
//! "original" | "bin" | "empty_bin" | "gist" | "ask" | "plan" | "notices" | "split_items" | "split_note" | "file_to_list" | "add_items" | "bought" | "suggestions" | "next_suggestion" |
//! "accept_suggestion" | "skip_suggestion" | "backup_status" | "backup_setup" | "backup_confirm" | "backup_to" |
//! "backup_saved" | "restore" | "family" | "create_family" | "invite" | "join_family" |
//! "pending_members" | "approve_member" | "remove_member" | "manage_member" | "leave_family" | "delete_family" | "assign" | "sync", ...}`, times in RFC 3339 with the device's offset. Response: `{"ok": value}` or `{"error": {"kind": ..., "message": ...}}`.
//! Nothing is logged: a note's text crosses this boundary only inside the response to the call that asked for it.

use std::{
    ffi::{CStr, CString, c_char},
    path::Path,
    sync::{Mutex, PoisonError},
};

use regia_app::{
    Answer, App, AppError, BackupError, Captured, Chosen, Due, FamilyStatus, Note, Repeat,
    ShareError, SplitPart, Suggestion, SyncReport, What, Who, Whose, gist, split_items,
};
use regia_domain::capture::{CaptureError, DueError};
use serde::Deserialize;
use serde_json::{Value, json};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

/// The open store. One per process; every call holds the lock for its whole duration.
static APP: Mutex<Option<App>> = Mutex::new(None);

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Open {
        dir: String,
    },
    Capture {
        text: String,
        now: String,
    },
    Confirm {
        id: String,
        due: String,
        now: String,
    },
    Cancel {
        id: String,
        now: String,
    },
    Complete {
        id: String,
        /// When a note that repeats is due again.
        next: Option<String>,
        now: String,
    },
    Reopen {
        id: String,
        /// The date a note that repeats had before it was done.
        due: Option<String>,
        now: String,
    },
    Repeat {
        id: String,
        /// Null stops the repetition.
        repeat: Option<Repeat>,
        now: String,
    },
    Edit {
        id: String,
        text: String,
        now: String,
    },
    Plan {
        id: String,
        starts: String,
        ends: Option<String>,
        /// Null: this person's alone. `"family"`: everyone's. Otherwise a person id.
        who: Option<String>,
        notices: Vec<u32>,
        now: String,
    },
    Notices {
        id: String,
        notices: Vec<u32>,
        now: String,
    },
    Original {
        id: String,
    },
    Ask {
        text: String,
        now: String,
    },
    Done,
    Bin {
        now: String,
    },
    EmptyBin {
        now: String,
    },
    Notes,
    Reminders {
        now: String,
    },
    List,
    Gist {
        /// Each line of a sheet and its height.
        lines: Vec<(String, u32)>,
        now: String,
    },
    SplitItems {
        text: String,
    },
    SplitNote {
        text: String,
        now: String,
    },
    FileToList {
        id: String,
        items: Vec<String>,
        now: String,
    },
    AddItems {
        items: Vec<String>,
        now: String,
    },
    Bought {
        id: String,
        now: String,
    },
    Suggestions {
        now: String,
    },
    NextSuggestion {
        now: String,
    },
    AcceptSuggestion {
        key: String,
        now: String,
    },
    SkipSuggestion {
        key: String,
        now: String,
    },
    BackupStatus,
    BackupSetup,
    BackupConfirm {
        code: String,
    },
    BackupTo {
        path: String,
    },
    BackupSaved {
        now: String,
    },
    Restore {
        path: String,
        code: String,
    },
    Family,
    CreateFamily {
        relay: String,
        key: String,
        name: String,
    },
    Invite,
    JoinFamily {
        code: String,
    },
    PendingMembers,
    ApproveMember {
        device: String,
        name: String,
        now: String,
    },
    RemoveMember {
        device: String,
        now: String,
    },
    ManageMember {
        device: String,
        admin: bool,
        now: String,
    },
    LeaveFamily,
    DeleteFamily,
    Assign {
        id: String,
        person: String,
        due: String,
        now: String,
    },
    Sync {
        now: String,
    },
}

/// An error kind the UI maps to its own words, and an English detail.
type Failure = (&'static str, String);

/// Serves one JSON request and returns the JSON response. Never panics on bad input: it answers `bad_request`.
#[must_use]
pub fn handle(request: &str) -> String {
    let out = serde_json::from_str::<Request>(request)
        .map_err(|e| ("bad_request", e.to_string()))
        .and_then(run);
    match out {
        Ok(v) => json!({ "ok": v }),
        Err((kind, message)) => json!({ "error": { "kind": kind, "message": message } }),
    }
    .to_string()
}

// One arm for each request.
#[allow(clippy::too_many_lines)]
fn run(req: Request) -> Result<Value, Failure> {
    // A panic answered by `regia_call` poisons the lock; the store on disk is still consistent (atomic writes), so
    // keep serving instead of failing every later call.
    let mut guard = APP.lock().unwrap_or_else(PoisonError::into_inner);
    if let Request::Open { dir } = req {
        *guard = Some(App::open(Path::new(&dir)).map_err(|e| fail(&e))?);
        return Ok(Value::Null);
    }
    let app = guard
        .clone()
        .ok_or(("not_open", "open the store first".to_owned()))?;
    if let Request::Restore { path, code } = req {
        let sealed = read_backup(&path)?;
        *guard = Some(app.restore(&sealed, &code).map_err(|e| fail(&e))?);
        return Ok(Value::Null);
    }
    // These wait on the network: the other calls must not wait with them.
    let _held = (!matches!(
        req,
        Request::CreateFamily { .. }
            | Request::Invite
            | Request::JoinFamily { .. }
            | Request::PendingMembers
            | Request::ApproveMember { .. }
            | Request::RemoveMember { .. }
            | Request::ManageMember { .. }
            | Request::DeleteFamily
            | Request::Sync { .. }
    ))
    .then_some(guard);
    Ok(match req {
        Request::Open { .. } => Value::Null,
        Request::Capture { text, now } => {
            captured(&app.capture(&text, at(&now)?).map_err(|e| fail(&e))?)
        }
        Request::Confirm { id, due, now } => note(
            &app.confirm(&id, at(&due)?, at(&now)?)
                .map_err(|e| fail(&e))?,
        ),
        Request::Cancel { id, now } => note(&app.cancel(&id, at(&now)?).map_err(|e| fail(&e))?),
        Request::Complete { id, next, now } => note(
            &app.complete_until(&id, maybe(next.as_deref())?, at(&now)?)
                .map_err(|e| fail(&e))?,
        ),
        Request::Reopen { id, due, now } => note(
            &app.reopen(&id, maybe(due.as_deref())?, at(&now)?)
                .map_err(|e| fail(&e))?,
        ),
        Request::Repeat { id, repeat, now } => {
            note(&app.repeat(&id, repeat, at(&now)?).map_err(|e| fail(&e))?)
        }
        Request::Edit { id, text, now } => {
            note(&app.edit(&id, &text, at(&now)?).map_err(|e| fail(&e))?)
        }
        Request::Plan {
            id,
            starts,
            ends,
            who,
            notices,
            now,
        } => {
            let who = match who {
                None => Who::Me,
                Some(all) if all == "family" => Who::Everyone,
                Some(person) => Who::Member(person),
            };
            let ends = maybe(ends.as_deref())?;
            note(
                &app.plan(&id, at(&starts)?, ends, &who, &notices, at(&now)?)
                    .map_err(|e| fail(&e))?,
            )
        }
        Request::Notices { id, notices, now } => note(
            &app.notices(&id, &notices, at(&now)?)
                .map_err(|e| fail(&e))?,
        ),
        Request::Ask { text, now } => answer(&app.ask(&text, at(&now)?).map_err(|e| fail(&e))?),
        Request::Original { id } => json!(app.original(&id).map_err(|e| fail(&e))?),
        Request::Bin { now } => done(&app.bin(at(&now)?).map_err(|e| fail(&e))?),
        Request::EmptyBin { now } => json!(app.empty_bin(at(&now)?).map_err(|e| fail(&e))?),
        Request::Done => done(&app.done().map_err(|e| fail(&e))?),
        Request::Notes => notes(&app.notes().map_err(|e| fail(&e))?),
        Request::Reminders { now } => notes(&app.reminders(at(&now)?).map_err(|e| fail(&e))?),
        Request::List => notes(&app.list().map_err(|e| fail(&e))?),
        Request::Gist { lines, now } => json!(gist(&lines, at(&now)?)),
        Request::SplitItems { text } => json!(split_items(&text)),
        Request::SplitNote { text, now } => {
            parts(&app.split_note(&text, at(&now)?).map_err(|e| fail(&e))?)
        }
        Request::FileToList { id, items, now } => notes(
            &app.file_to_list(&id, &items, at(&now)?)
                .map_err(|e| fail(&e))?,
        ),
        Request::AddItems { items, now } => {
            notes(&app.add_items(&items, at(&now)?).map_err(|e| fail(&e))?)
        }
        Request::Bought { id, now } => note(&app.bought(&id, at(&now)?).map_err(|e| fail(&e))?),
        Request::Suggestions { now } => {
            suggestions(&app.suggestions(at(&now)?).map_err(|e| fail(&e))?)
        }
        Request::NextSuggestion { now } => {
            json!({ "on": app.next_suggestion(at(&now)?).map_err(|e| fail(&e))?.map(|d| d.to_string()) })
        }
        Request::AcceptSuggestion { key, now } => note(
            &app.accept_suggestion(&key, at(&now)?)
                .map_err(|e| fail(&e))?,
        ),
        Request::SkipSuggestion { key, now } => {
            app.skip_suggestion(&key, at(&now)?).map_err(|e| fail(&e))?;
            Value::Null
        }
        Request::BackupStatus => {
            let b = app.backup_status().map_err(|e| fail(&e))?;
            json!({ "set_up": b.set_up, "confirmed": b.confirmed, "last": b.last.map(rfc) })
        }
        Request::BackupSetup => json!(app.backup_setup().map_err(|e| fail(&e))?),
        Request::BackupConfirm { code } => {
            app.backup_confirm(&code).map_err(|e| fail(&e))?;
            Value::Null
        }
        Request::BackupTo { path } => {
            app.backup_to(Path::new(&path)).map_err(|e| fail(&e))?;
            Value::Null
        }
        Request::BackupSaved { now } => {
            app.backup_saved(at(&now)?).map_err(|e| fail(&e))?;
            Value::Null
        }
        family_request => run_family(&app, family_request)?,
    })
}

/// The family circle requests (MVP-3).
fn run_family(app: &App, req: Request) -> Result<Value, Failure> {
    Ok(match req {
        Request::Family => app
            .family()
            .map_err(|e| fail(&e))?
            .as_ref()
            .map_or(Value::Null, family),
        Request::CreateFamily { relay, key, name } => {
            app.create_family(&relay, &key, &name)
                .map_err(|e| fail(&e))?;
            Value::Null
        }
        Request::Invite => json!(app.invite().map_err(|e| fail(&e))?),
        Request::JoinFamily { code } => json!(app.join_family(&code).map_err(|e| fail(&e))?),
        Request::PendingMembers => Value::Array(
            app.pending_members()
                .map_err(|e| fail(&e))?
                .iter()
                .map(|j| json!({ "device": j.device, "code": j.code }))
                .collect(),
        ),
        Request::ApproveMember { device, name, now } => {
            app.approve_member(&device, &name, at(&now)?)
                .map_err(|e| fail(&e))?;
            Value::Null
        }
        Request::RemoveMember { device, now } => {
            app.remove_member(&device, at(&now)?)
                .map_err(|e| fail(&e))?;
            Value::Null
        }
        Request::ManageMember { device, admin, now } => {
            app.manage_member(&device, admin, at(&now)?)
                .map_err(|e| fail(&e))?;
            Value::Null
        }
        Request::DeleteFamily => {
            app.delete_family().map_err(|e| fail(&e))?;
            Value::Null
        }
        Request::LeaveFamily => {
            app.leave_family().map_err(|e| fail(&e))?;
            Value::Null
        }
        Request::Assign {
            id,
            person,
            due,
            now,
        } => note(
            &app.assign(&id, &person, at(&due)?, at(&now)?)
                .map_err(|e| fail(&e))?,
        ),
        Request::Sync { now } => report(&app.sync(at(&now)?).map_err(|e| fail(&e))?),
        _ => return Err(("bad_request", "not a family request".to_owned())),
    })
}

fn fail(e: &AppError) -> Failure {
    let kind = match e {
        AppError::Capture(CaptureError::CanaryInput) => "canary",
        AppError::Capture(CaptureError::BlankText) => "blank",
        AppError::Due(DueError::NotFuture) => "not_future",
        AppError::Due(_) => "due",
        AppError::NotFound => "not_found",
        AppError::Corrupt { .. } => "corrupt",
        AppError::Storage(_) => "storage",
        AppError::Backup(BackupError::NotSetUp) => "backup_not_set",
        AppError::Backup(BackupError::NotConfirmed) => "backup_unconfirmed",
        AppError::Backup(BackupError::WrongCode) => "backup_code",
        AppError::Backup(BackupError::Unreadable) => "backup_file",
        AppError::Backup(BackupError::NotEmpty) => "backup_not_empty",
        AppError::Family(ShareError::Network(_)) => "offline",
        AppError::Family(ShareError::Invalid(_)) => "family_invalid",
        AppError::Family(ShareError::Removed) => "removed",
        AppError::Family(ShareError::NotApproved) => "waiting",
        AppError::Family(ShareError::Stale) => "stale",
        AppError::Family(_) => "family",
    };
    (kind, e.to_string())
}

/// A backup file, read whole; a file larger than the core would open is refused before reading it.
fn read_backup(path: &str) -> Result<Vec<u8>, Failure> {
    let too_big = || ("backup_file", "not a backup file".to_owned());
    let len = std::fs::metadata(path)
        .map_err(|e| ("storage", e.to_string()))?
        .len();
    if len > 64 * 1024 * 1024 {
        return Err(too_big());
    }
    std::fs::read(path).map_err(|e| ("storage", e.to_string()))
}

fn at(s: &str) -> Result<OffsetDateTime, Failure> {
    OffsetDateTime::parse(s, &Rfc3339).map_err(|e| ("bad_request", format!("not RFC 3339: {e}")))
}

fn maybe(s: Option<&str>) -> Result<Option<OffsetDateTime>, Failure> {
    s.map(at).transpose()
}

fn rfc(t: OffsetDateTime) -> Value {
    t.format(&Rfc3339).map_or(Value::Null, Value::String)
}

fn note(n: &Note) -> Value {
    json!({
        "id": n.id,
        "text": n.text,
        "status": serde_json::to_value(n.status).unwrap_or(Value::Null),
        "due": n.due.map(rfc),
        "due_confirmed": n.due_confirmed,
        "notification_id": n.notification_id,
        "assigned_to": n.assigned_to,
        "mine": n.mine,
        "repeat": n.repeat,
        "appointment": n.appointment.map(|a| json!({ "ends": a.ends.map(rfc), "family": a.family })),
        "notices": n.notices,
    })
}

fn notes(ns: &[Note]) -> Value {
    Value::Array(ns.iter().map(note).collect())
}

fn done(ns: &[(Note, OffsetDateTime)]) -> Value {
    let with_time = |(n, at): &(Note, OffsetDateTime)| {
        let mut j = note(n);
        j["done_at"] = rfc(*at);
        j
    };
    Value::Array(ns.iter().map(with_time).collect())
}

fn parts(ps: &[SplitPart]) -> Value {
    let part = |p: &SplitPart| {
        json!({
            "text": p.text,
            "assignee": p.assignee.as_ref().map(|(person, name, words)| json!({
                "person": person, "name": name, "evidence": words,
            })),
        })
    };
    Value::Array(ps.iter().map(part).collect())
}

fn family(f: &FamilyStatus) -> Value {
    let members: Vec<Value> = f
        .members
        .iter()
        .map(|m| json!({ "device": m.device, "person": m.person, "name": m.name, "me": m.me, "admin": m.admin }))
        .collect();
    json!({
        "admin": f.admin,
        "waiting": f.waiting,
        "code": f.code,
        "removed": f.removed,
        "members": members,
        "unsent": f.unsent,
        "last_sync": f.last_sync.map(rfc),
    })
}

fn report(r: &SyncReport) -> Value {
    let added: Vec<Value> = r
        .added
        .iter()
        .map(|a| json!({ "text": a.text, "by": a.by }))
        .collect();
    let planned: Vec<Value> = r
        .planned
        .iter()
        .map(|p| json!({ "note": note(&p.note), "by": p.by, "moved": p.moved }))
        .collect();
    let closed: Vec<Value> = r
        .closed
        .iter()
        .map(|c| json!({ "text": c.text, "by": c.by, "done": c.done }))
        .collect();
    json!({
        "added": added,
        "closed": closed,
        "assigned": notes(&r.assigned),
        "planned": planned,
        "conflicts": r.conflicts,
        "waiting": r.waiting,
        "removed": r.removed,
        "outdated": r.outdated,
    })
}

/// Times without an offset: the clock on the wall.
fn answer(a: &Answer) -> Value {
    let q = &a.question;
    let found: Vec<Value> = a
        .found
        .iter()
        .map(|f| json!({ "note": note(&f.note), "at": f.at.map(|t| t.to_string()) }))
        .collect();
    json!({
        "found": found,
        "loose": a.loose,
        "what": match q.what {
            What::Open => "open",
            What::Appointments => "appointments",
            What::Done => "done",
            What::ToBuy => "to_buy",
            What::Bought => "bought",
            What::Late => "late",
            What::Undated => "undated",
        },
        "mine": q.whose == Whose::Mine,
        "member": a.member,
        "from": q.range.map(|r| r.0.to_string()),
        "to": q.range.map(|r| r.1.to_string()),
    })
}

/// What the note left out and the rules chose.
fn left_out(chosen: Option<Chosen>) -> Option<&'static str> {
    chosen.map(|c| match c {
        Chosen::Day => "day",
        Chosen::Month => "month",
    })
}

fn captured(c: &Captured) -> Value {
    let proposal = match &c.proposal {
        Due::At {
            at,
            evidence,
            chosen,
        } => {
            json!({ "kind": "at", "at": rfc(*at), "evidence": evidence, "chosen": left_out(*chosen) })
        }
        Due::Day {
            day,
            evidence,
            chosen,
        } => json!({
            "kind": "day",
            "day": day.to_string(),
            "evidence": evidence,
            "chosen": left_out(*chosen),
        }),
        Due::Ask { reason, day } => {
            json!({ "kind": "ask", "reason": reason, "day": day.map(|d| d.to_string()) })
        }
        Due::Nothing => json!({ "kind": "nothing" }),
    };
    let items = c.items.as_ref().map(|i| &i.items);
    let appointment = c
        .appointment
        .as_ref()
        .map(|a| json!({ "ends": a.ends.map(rfc), "everyone": a.everyone }));
    let repeat = c
        .repeat
        .as_ref()
        .map(|r| json!({ "every": r.every, "unit": r.unit, "evidence": r.evidence }));
    json!({
        "note": note(&c.note),
        "proposal": proposal,
        "repeat": repeat,
        "pipeline": c.pipeline,
        "items": items,
        "appointment": appointment,
    })
}

fn suggestions(all: &[Suggestion]) -> Value {
    Value::Array(all.iter().map(suggestion).collect())
}

fn suggestion(s: &Suggestion) -> Value {
    json!({
        "key": s.key,
        "text": s.text,
        "every_days": s.every_days,
        "last": s.last.to_string(),
        "trips": s.trips,
        "due_on": s.due_on.to_string(),
    })
}

fn error_json(kind: &str, message: &str) -> String {
    json!({ "error": { "kind": kind, "message": message } }).to_string()
}

/// Serves one request. A panic is answered as an error instead of unwinding into Dart.
///
/// # Safety
///
/// `request` must be null or a valid NUL-terminated string that stays alive during the call. The returned pointer
/// (null only if the response cannot be built) must be released exactly once with [`regia_free`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn regia_call(request: *const c_char) -> *mut c_char {
    let response = if request.is_null() {
        error_json("bad_request", "null request")
    } else {
        // SAFETY: the caller guarantees a valid NUL-terminated string alive for this call.
        match unsafe { CStr::from_ptr(request) }.to_str() {
            Ok(s) => std::panic::catch_unwind(|| handle(s))
                .unwrap_or_else(|_| error_json("storage", "internal error")),
            Err(_) => error_json("bad_request", "request is not UTF-8"),
        }
    };
    // JSON escapes NUL, so this only fails on a bug; the caller then sees null.
    CString::new(response).map_or(std::ptr::null_mut(), CString::into_raw)
}

/// Releases a response returned by [`regia_call`]. Null is ignored.
///
/// # Safety
///
/// `response` must be null or a pointer returned by [`regia_call`] and not yet released.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn regia_free(response: *mut c_char) {
    if !response.is_null() {
        // SAFETY: the pointer came from `CString::into_raw` in `regia_call` and is released once.
        drop(unsafe { CString::from_raw(response) });
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, unsafe_code)]
mod tests {
    use super::*;

    fn call(req: &Value) -> Value {
        serde_json::from_str(&handle(&req.to_string())).unwrap()
    }

    /// One test: the store is process-global, so parallel tests would share it.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn the_json_call_drives_capture_confirmation_and_reminders() {
        let dir = std::env::temp_dir().join(format!("regia-mobile-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let now = "2025-12-10T20:00:00+01:00";

        assert_eq!(call(&json!({"op": "notes"}))["error"]["kind"], "not_open");
        assert_eq!(
            call(&json!({"op": "open", "dir": dir})),
            json!({"ok": null})
        );

        let c = call(
            &json!({"op": "capture", "text": "Chiamare il dentista domani alle dieci", "now": now}),
        );
        let proposal = &c["ok"]["proposal"];
        assert_eq!(proposal["kind"], "at", "{c}");
        assert_eq!(proposal["at"], "2025-12-11T10:00:00+01:00");
        let id = c["ok"]["note"]["id"].as_str().unwrap().to_owned();
        assert_eq!(
            call(&json!({"op": "reminders", "now": now}))["ok"],
            json!([])
        );

        let past = call(
            &json!({"op": "confirm", "id": id, "due": "2025-12-10T19:00:00+01:00", "now": now}),
        );
        assert_eq!(past["error"]["kind"], "not_future");
        let ok = call(&json!({"op": "confirm", "id": id, "due": proposal["at"], "now": now}));
        assert_eq!(ok["ok"]["due_confirmed"], true);
        let reminders = call(&json!({"op": "reminders", "now": now}));
        assert_eq!(
            reminders["ok"][0]["text"],
            "Chiamare il dentista domani alle dieci"
        );

        let canary = call(&json!({"op": "capture", "text": "CANARY-1-2", "now": now}));
        assert_eq!(canary["error"]["kind"], "canary");
        let split = call(&json!({
            "op": "split_note",
            "text": "Chiamare il dentista domani alle dieci, compra latte e pane",
            "now": now,
        }));
        assert_eq!(split["ok"].as_array().unwrap().len(), 2);
        assert_eq!(split["ok"][1]["text"], "compra latte e pane");
        assert_eq!(split["ok"][1]["assignee"], Value::Null);
        assert_eq!(
            call(&json!({"op": "split_note", "text": "CANARY-1-2", "now": now}))["error"]["kind"],
            "canary"
        );
        assert_eq!(
            call(&json!({"op": "capture", "text": "x", "now": "ieri"}))["error"]["kind"],
            "bad_request"
        );
        assert_eq!(
            call(&json!({"op": "drop_all"}))["error"]["kind"],
            "bad_request"
        );

        assert_eq!(
            call(&json!({"op": "complete", "id": id, "now": now}))["ok"]["status"],
            "done"
        );
        let done = call(&json!({"op": "done"}));
        assert_eq!(
            (&done["ok"][0]["id"], &done["ok"][0]["done_at"]),
            (&json!(id), &json!(now))
        );
        assert_eq!(
            call(&json!({"op": "reopen", "id": id, "now": now}))["ok"]["status"],
            "open"
        );
        assert_eq!(
            call(&json!({"op": "edit", "id": id, "text": "Dentista", "now": now}))["ok"]["text"],
            "Dentista"
        );
        assert_eq!(
            call(&json!({"op": "original", "id": id}))["ok"],
            "Chiamare il dentista domani alle dieci"
        );
        call(&json!({"op": "complete", "id": id, "now": now}));
        let asked = call(&json!({"op": "ask", "text": "Cosa ho fatto oggi?", "now": now}));
        assert_eq!(asked["ok"]["found"][0]["note"]["text"], "Dentista");
        assert_eq!(asked["ok"]["from"], "2025-12-10 0:00:00.0", "{asked}");
        repeating(now);
        assert_eq!(call(&json!({"op": "notes"}))["ok"], json!([]));

        shopping(now);
        backup(&dir, now);

        // Without a family: nothing to show, nothing to sync, and a bad address is refused.
        assert_eq!(call(&json!({"op": "family"})), json!({"ok": null}));
        assert_eq!(
            call(&json!({"op": "sync", "now": now}))["ok"]["added"],
            json!([])
        );
        assert_eq!(
            call(
                &json!({"op": "create_family", "relay": "http://example.org", "key": "k", "name": "Papa"})
            )["error"]["kind"],
            "family_invalid"
        );

        a_slow_relay_holds_nobody_else();

        // The C ABI round trip.
        let req = CString::new(json!({"op": "notes"}).to_string()).unwrap();
        let raw = unsafe { regia_call(req.as_ptr()) };
        let text = unsafe { CStr::from_ptr(raw) }.to_str().unwrap().to_owned();
        unsafe { regia_free(raw) };
        assert_eq!(text, r#"{"ok":[]}"#);
        let raw = unsafe { regia_call(std::ptr::null()) };
        assert!(
            unsafe { CStr::from_ptr(raw) }
                .to_str()
                .unwrap()
                .contains("bad_request")
        );
        unsafe { regia_free(raw) };
    }

    /// While the family is being deleted on a relay that does not answer, the screen can still read the notes.
    fn a_slow_relay_holds_nobody_else() {
        use std::{
            io::{Read, Write},
            sync::mpsc,
            thread,
            time::Duration,
        };
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (arrived, deleting) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let relay = thread::spawn(move || {
            let (mut create, _) = listener.accept().unwrap();
            let _ = create.read(&mut [0; 4096]).unwrap();
            let body = r#"{"token":"t"}"#;
            write!(
                create,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
            drop(create);
            let (delete, _) = listener.accept().unwrap();
            arrived.send(()).unwrap();
            released.recv().unwrap();
            drop(delete);
        });
        let create = json!({"op": "create_family", "relay": url, "key": "k", "name": "Papa"});
        assert_eq!(call(&create), json!({"ok": null}));

        let delete = thread::spawn(|| call(&json!({"op": "delete_family"})));
        deleting.recv().unwrap();
        let (read, notes) = mpsc::channel();
        thread::spawn(move || read.send(call(&json!({"op": "notes"}))));
        let answer = notes.recv_timeout(Duration::from_secs(5));
        release.send(()).unwrap();
        assert_eq!(answer.unwrap(), json!({"ok": []}), "the notes waited");
        assert_eq!(delete.join().unwrap()["error"]["kind"], "offline");
        relay.join().unwrap();
        assert!(
            !call(&json!({"op": "family"}))["ok"].is_null(),
            "nothing changed"
        );
        call(&json!({"op": "leave_family"}));
    }

    /// A weekly note through the JSON call: read, confirmed, done once, undone and discarded.
    fn repeating(now: &str) {
        let c = call(&json!({"op": "capture", "text": "La carta ogni lunedì alle 9", "now": now}));
        let read = &c["ok"]["repeat"];
        assert_eq!((&read["every"], &read["unit"]), (&json!(1), &json!("week")));
        let (id, first) = (&c["ok"]["note"]["id"], &c["ok"]["proposal"]["at"]);
        call(&json!({"op": "confirm", "id": id, "due": first, "now": now}));
        let weekly = json!({"every": 1, "unit": "week", "from": first});
        let set = json!({"op": "repeat", "id": id, "repeat": weekly, "now": now});
        assert_eq!(call(&set)["ok"]["repeat"], weekly);
        let next = "2030-01-07T09:00:00+01:00";
        let done = json!({"op": "complete", "id": id, "next": next, "now": now});
        assert_eq!(call(&done)["ok"]["due"], next);
        let undo = json!({"op": "reopen", "id": id, "due": first, "now": now});
        assert_eq!(&call(&undo)["ok"]["due"], first);
        let never = json!({"every": 0, "unit": "week", "from": first});
        let bad = json!({"op": "repeat", "id": id, "repeat": never, "now": now});
        assert_eq!(call(&bad)["error"]["kind"], "bad_request");
        call(&json!({"op": "cancel", "id": id, "now": now}));
    }

    /// Backup through the JSON call: a code, its confirmation, a file, and a restore on a fresh store. Reopens `dir`
    /// at the end, because the restore replaces the global store.
    fn backup(dir: &std::path::Path, now: &str) {
        let kind = |v: &Value| v["error"]["kind"].as_str().unwrap_or_default().to_owned();
        let file = dir.join("regia.backup");
        let path = file.to_str().unwrap();
        assert_eq!(call(&json!({"op": "backup_status"}))["ok"]["set_up"], false);
        let to = json!({"op": "backup_to", "path": path});
        assert_eq!(kind(&call(&to)), "backup_not_set");
        let code = call(&json!({"op": "backup_setup"}))["ok"]
            .as_str()
            .unwrap()
            .to_owned();
        assert_eq!(kind(&call(&to)), "backup_unconfirmed");
        assert_eq!(
            kind(&call(&json!({"op": "backup_confirm", "code": "hello"}))),
            "backup_code"
        );
        assert_eq!(
            call(&json!({"op": "backup_confirm", "code": code}))["ok"],
            Value::Null
        );
        assert_eq!(call(&to)["ok"], Value::Null);
        assert_eq!(
            call(&json!({"op": "backup_status"}))["ok"]["last"],
            Value::Null
        );
        call(&json!({"op": "backup_saved", "now": now}));
        assert_eq!(call(&json!({"op": "backup_status"}))["ok"]["last"], now);
        let before = call(&json!({"op": "notes"}));

        let fresh = dir.join("fresh");
        call(&json!({"op": "open", "dir": fresh}));
        let restore = json!({"op": "restore", "path": path, "code": code});
        let other = json!({"op": "restore", "path": path, "code": "hello"});
        assert_eq!(kind(&call(&other)), "backup_code");
        assert_eq!(call(&restore)["ok"], Value::Null);
        assert_eq!(call(&json!({"op": "notes"})), before);
        assert_eq!(kind(&call(&restore)), "backup_not_empty");
        let missing = json!({"op": "restore", "path": dir.join("none"), "code": code});
        assert_eq!(kind(&call(&missing)), "storage");
        call(&json!({"op": "open", "dir": dir}));
    }

    /// Shopping through the JSON call: a dictated list, four weekly purchases, then the proposal, its nudge day and a
    /// choice. Called by the test above: the store is process-global.
    fn shopping(now: &str) {
        assert_eq!(
            call(&json!({"op": "split_items", "text": "latte, pane e uova"}))["ok"],
            json!(["latte", "pane", "uova"])
        );
        let c = call(&json!({"op": "capture", "text": "Comprare latte e pane", "now": now}));
        assert_eq!(c["ok"]["items"], json!(["latte", "pane"]));
        let filed = call(&json!({
            "op": "file_to_list", "id": c["ok"]["note"]["id"], "items": ["latte", "pane"], "now": now
        }));
        assert_eq!(filed["ok"].as_array().unwrap().len(), 2, "{filed}");
        assert_eq!(
            call(&json!({"op": "list"}))["ok"].as_array().unwrap().len(),
            2
        );
        for day in ["2025-12-10", "2025-12-17", "2025-12-24", "2025-12-31"] {
            let t = format!("{day}T20:00:00+01:00");
            call(&json!({"op": "add_items", "items": ["latte"], "now": t}));
            let list = call(&json!({"op": "list"}));
            let id = list["ok"]
                .as_array()
                .unwrap()
                .iter()
                .find(|n| n["text"] == "latte")
                .unwrap()["id"]
                .as_str()
                .unwrap()
                .to_owned();
            assert_eq!(
                call(&json!({"op": "bought", "id": id, "now": t}))["ok"]["status"],
                "done"
            );
        }
        let later = "2025-12-31T21:00:00+01:00";
        assert_eq!(
            call(&json!({"op": "suggestions", "now": later}))["ok"],
            json!([])
        );
        let s = call(&json!({"op": "suggestions", "now": "2026-01-07T20:00:00+01:00"}));
        assert_eq!(s["ok"][0]["key"], "latte", "{s}");
        assert_eq!(s["ok"][0]["every_days"], 7);
        assert_eq!(
            call(&json!({"op": "next_suggestion", "now": later}))["ok"]["on"],
            "2026-01-07"
        );
        assert_eq!(
            call(
                &json!({"op": "skip_suggestion", "key": "latte", "now": "2026-01-07T20:00:00+01:00"})
            )["ok"],
            Value::Null
        );
        assert_eq!(
            call(
                &json!({"op": "accept_suggestion", "key": "latte", "now": "2026-01-14T20:00:00+01:00"})
            )["ok"]["text"],
            "latte"
        );
    }
}
