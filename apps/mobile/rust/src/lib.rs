//! C ABI of [`regia_app`] for the MVP-1 Flutter client (ADR-012 trial).
//!
//! One call, JSON in and JSON out: `regia_call(request) -> response`, and `regia_free(response)`. The logic is in
//! the safe [`handle`]; `unsafe` is allowed on the two `extern "C"` functions only. No code generator: Dart reads
//! the two symbols with `dart:ffi`.
//!
//! Request: `{"op": "open" | "capture" | "confirm" | "cancel" | "complete" | "notes" | "reminders" | "list" |
//! "split_items" | "split_note" | "file_to_list" | "add_items" | "bought" | "suggestions" | "next_suggestion" |
//! "accept_suggestion" | "skip_suggestion" | "family" | "create_family" | "invite" | "join_family" |
//! "pending_members" | "approve_member" | "remove_member" | "leave_family" | "assign" | "sync", ...}`, times in RFC 3339 with the device's offset. Response: `{"ok": value}` or `{"error": {"kind": ..., "message": ...}}`.
//! Nothing is logged: a note's text crosses this boundary only inside the response to the call that asked for it.

use std::{
    ffi::{CStr, CString, c_char},
    path::Path,
    sync::{Mutex, PoisonError},
};

use regia_app::{
    App, AppError, Captured, Due, FamilyStatus, Note, ShareError, Suggestion, SyncReport,
    split_items,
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
        now: String,
    },
    Notes,
    Reminders {
        now: String,
    },
    List,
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
    LeaveFamily,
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
    // These wait on the network: the other calls must not wait with them.
    let _held = (!matches!(
        req,
        Request::CreateFamily { .. }
            | Request::Invite
            | Request::JoinFamily { .. }
            | Request::PendingMembers
            | Request::ApproveMember { .. }
            | Request::RemoveMember { .. }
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
        Request::Complete { id, now } => note(&app.complete(&id, at(&now)?).map_err(|e| fail(&e))?),
        Request::Notes => notes(&app.notes().map_err(|e| fail(&e))?),
        Request::Reminders { now } => notes(&app.reminders(at(&now)?).map_err(|e| fail(&e))?),
        Request::List => notes(&app.list().map_err(|e| fail(&e))?),
        Request::SplitItems { text } => json!(split_items(&text)),
        Request::SplitNote { text, now } => json!(
            app.split_note(&text, at(&now)?)
                .map_err(|e| fail(&e))?
                .iter()
                .map(|p| json!({
                    "text": p.text,
                    "assignee": p.assignee.as_ref().map(|(person, name, words)| json!({
                        "person": person, "name": name, "evidence": words,
                    })),
                }))
                .collect::<Vec<_>>()
        ),
        Request::FileToList { id, items, now } => notes(
            &app.file_to_list(&id, &items, at(&now)?)
                .map_err(|e| fail(&e))?,
        ),
        Request::AddItems { items, now } => {
            notes(&app.add_items(&items, at(&now)?).map_err(|e| fail(&e))?)
        }
        Request::Bought { id, now } => note(&app.bought(&id, at(&now)?).map_err(|e| fail(&e))?),
        Request::Suggestions { now } => Value::Array(
            app.suggestions(at(&now)?)
                .map_err(|e| fail(&e))?
                .iter()
                .map(suggestion)
                .collect(),
        ),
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
        AppError::Capture(_) => "capture",
        AppError::Due(DueError::NotFuture) => "not_future",
        AppError::Due(_) => "due",
        AppError::NotFound => "not_found",
        AppError::Corrupt { .. } => "corrupt",
        AppError::Storage(_) => "storage",
        AppError::Family(ShareError::Network(_)) => "offline",
        AppError::Family(ShareError::Invalid(_)) => "family_invalid",
        AppError::Family(ShareError::Removed) => "removed",
        AppError::Family(ShareError::NotApproved) => "waiting",
        AppError::Family(_) => "family",
    };
    (kind, e.to_string())
}

fn at(s: &str) -> Result<OffsetDateTime, Failure> {
    OffsetDateTime::parse(s, &Rfc3339).map_err(|e| ("bad_request", format!("not RFC 3339: {e}")))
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
    })
}

fn notes(ns: &[Note]) -> Value {
    Value::Array(ns.iter().map(note).collect())
}

fn family(f: &FamilyStatus) -> Value {
    let members: Vec<Value> = f
        .members
        .iter()
        .map(|m| json!({ "device": m.device, "person": m.person, "name": m.name, "me": m.me }))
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
    json!({
        "added": added,
        "assigned": notes(&r.assigned),
        "conflicts": r.conflicts,
        "waiting": r.waiting,
        "removed": r.removed,
    })
}

fn captured(c: &Captured) -> Value {
    let proposal = match &c.proposal {
        Due::At { at, evidence } => json!({ "kind": "at", "at": rfc(*at), "evidence": evidence }),
        Due::Day { day, evidence } => {
            json!({ "kind": "day", "day": day.to_string(), "evidence": evidence })
        }
        Due::Ask(reason) => json!({ "kind": "ask", "reason": reason }),
        Due::Nothing => json!({ "kind": "nothing" }),
    };
    let items = c.items.as_ref().map(|i| &i.items);
    json!({ "note": note(&c.note), "proposal": proposal, "pipeline": c.pipeline, "items": items })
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
        assert_eq!(call(&json!({"op": "notes"}))["ok"], json!([]));

        shopping(now);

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
