//! The blind relay (MVP-3 trial, outside ADR-006): it keeps which devices are in a circle and an ordered log of
//! ciphertext. It never sees a key, a name or any content, and it logs nothing about a request.

use std::{
    path::Path,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path as UrlPath, Query, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::Response,
    routing::{delete, get, post},
};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use regia_domain::{CircleId, DeviceId};
use regia_share::{JoinRequest, Pending, Pulled, Sealed, random_secret, secret_hash};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};

/// Largest request: a sealed snapshot chunk.
const MAX_BODY: usize = 1024 * 1024;
/// Operations per pull.
const PAGE: u32 = 100;
/// Requests per minute, all clients together. A family makes a few dozen.
const PER_MINUTE: u32 = 600;
/// An invite is usable for this long.
const INVITE_SECONDS: i64 = 48 * 3600;
/// Unapproved devices a circle can hold.
const MAX_PENDING: u32 = 5;
/// Approved devices of a circle (the trial bound of ADR-004).
const MAX_DEVICES: u32 = 5;

struct Inner {
    db: Mutex<Connection>,
    create_key_hash: String,
    window: Mutex<(Instant, u32)>,
}

impl Inner {
    /// `ponytail:` one connection behind one lock; a pool when a family is not enough.
    fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

type Shared = Arc<Inner>;
type Reply = Result<Json<Value>, StatusCode>;

/// The relay's routes over the database at `db`. `create_key` is the operator's secret for making a circle.
///
/// # Errors
///
/// When the database cannot be opened.
pub fn app(db: &Path, create_key: &str) -> rusqlite::Result<Router> {
    let db = Connection::open(db)?;
    db.execute_batch(
        "PRAGMA journal_mode = WAL;
         CREATE TABLE IF NOT EXISTS circle (id TEXT PRIMARY KEY, epoch INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS device (circle TEXT, id TEXT, token_hash TEXT NOT NULL UNIQUE,
             admin INTEGER NOT NULL, active INTEGER NOT NULL, request TEXT, PRIMARY KEY (circle, id));
         CREATE TABLE IF NOT EXISTS invite (circle TEXT, secret_hash TEXT, expires INTEGER NOT NULL,
             PRIMARY KEY (circle, secret_hash));
         CREATE TABLE IF NOT EXISTS op (seq INTEGER PRIMARY KEY AUTOINCREMENT, circle TEXT NOT NULL,
             sender TEXT NOT NULL, blob BLOB NOT NULL);
         CREATE INDEX IF NOT EXISTS op_circle ON op (circle, seq);",
    )?;
    let state = Arc::new(Inner {
        db: Mutex::new(db),
        create_key_hash: secret_hash(create_key),
        window: Mutex::new((Instant::now(), 0)),
    });
    Ok(Router::new()
        .route("/v1/circles", post(create))
        .route("/v1/circles/{circle}/invites", post(invite))
        .route("/v1/circles/{circle}/devices", get(devices).post(join))
        .route("/v1/circles/{circle}/pending", get(pending))
        .route(
            "/v1/circles/{circle}/devices/{device}/activate",
            post(activate),
        )
        .route("/v1/circles/{circle}/devices/{device}", delete(remove))
        .route("/v1/circles/{circle}/ops", get(pull).post(push))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(middleware::from_fn_with_state(state.clone(), limit))
        .with_state(state))
}

/// `ponytail:` one window for everyone; per-token limits when a second family shares the relay.
async fn limit(State(s): State<Shared>, req: Request, next: Next) -> Result<Response, StatusCode> {
    {
        let mut w = s.window.lock().unwrap_or_else(PoisonError::into_inner);
        if w.0.elapsed().as_secs() >= 60 {
            *w = (Instant::now(), 0);
        }
        w.1 += 1;
        if w.1 > PER_MINUTE {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
    }
    Ok(next.run(req).await)
}

fn internal<E>(_: E) -> StatusCode {
    StatusCode::INTERNAL_SERVER_ERROR
}

fn bearer(headers: &HeaderMap) -> Result<String, StatusCode> {
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .filter(|t| !t.is_empty())
        .map(secret_hash)
        .ok_or(StatusCode::UNAUTHORIZED)
}

struct Caller {
    device: DeviceId,
    admin: bool,
}

/// The device behind the token: 401 for a stranger or a removed device, 403 while pending.
fn member(db: &Connection, circle: CircleId, headers: &HeaderMap) -> Result<Caller, StatusCode> {
    let row = db
        .query_row(
            "SELECT id, admin, active FROM device WHERE circle = ?1 AND token_hash = ?2",
            params![circle.to_string(), bearer(headers)?],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, bool>(1)?,
                    r.get::<_, bool>(2)?,
                ))
            },
        )
        .optional()
        .map_err(internal)?
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if !row.2 {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(Caller {
        device: row.0.parse().map_err(internal)?,
        admin: row.1,
    })
}

fn admin(db: &Connection, circle: CircleId, headers: &HeaderMap) -> Result<(), StatusCode> {
    if member(db, circle, headers)?.admin {
        Ok(())
    } else {
        Err(StatusCode::FORBIDDEN)
    }
}

fn epoch(db: &Connection, circle: CircleId) -> Result<u64, StatusCode> {
    db.query_row(
        "SELECT epoch FROM circle WHERE id = ?1",
        [circle.to_string()],
        |r| r.get::<_, i64>(0),
    )
    .map_err(internal)
    .map(i64::cast_unsigned)
}

fn bump(db: &Connection, circle: CircleId) -> Result<u64, StatusCode> {
    db.execute(
        "UPDATE circle SET epoch = epoch + 1 WHERE id = ?1",
        [circle.to_string()],
    )
    .map_err(internal)?;
    epoch(db, circle)
}

fn count(db: &Connection, circle: CircleId, active: bool) -> Result<u32, StatusCode> {
    db.query_row(
        "SELECT COUNT(*) FROM device WHERE circle = ?1 AND active = ?2",
        params![circle.to_string(), active],
        |r| r.get(0),
    )
    .map_err(internal)
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(i64::MAX, |d| d.as_secs().cast_signed())
}

#[derive(Deserialize)]
struct Create {
    circle: CircleId,
    device: DeviceId,
}

async fn create(State(s): State<Shared>, headers: HeaderMap, Json(b): Json<Create>) -> Reply {
    // Comparing hashes: the comparison time says nothing about the key.
    if bearer(&headers)? != s.create_key_hash {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let token = random_secret().map_err(internal)?;
    let db = s.db();
    let tx = db.unchecked_transaction().map_err(internal)?;
    tx.execute(
        "INSERT INTO circle (id, epoch) VALUES (?1, 1)",
        [b.circle.to_string()],
    )
    .map_err(|_| StatusCode::CONFLICT)?;
    tx.execute(
        "INSERT INTO device (circle, id, token_hash, admin, active) VALUES (?1, ?2, ?3, 1, 1)",
        params![
            b.circle.to_string(),
            b.device.to_string(),
            secret_hash(&token)
        ],
    )
    .map_err(internal)?;
    tx.commit().map_err(internal)?;
    Ok(Json(json!({ "token": token })))
}

#[derive(Deserialize)]
struct NewInvite {
    secret_hash: String,
}

async fn invite(
    State(s): State<Shared>,
    UrlPath(circle): UrlPath<CircleId>,
    headers: HeaderMap,
    Json(b): Json<NewInvite>,
) -> Reply {
    let db = s.db();
    admin(&db, circle, &headers)?;
    db.execute("DELETE FROM invite WHERE expires < ?1", [now()])
        .map_err(internal)?;
    db.execute(
        "INSERT OR REPLACE INTO invite (circle, secret_hash, expires) VALUES (?1, ?2, ?3)",
        params![
            circle.to_string(),
            b.secret_hash,
            now().saturating_add(INVITE_SECONDS)
        ],
    )
    .map_err(internal)?;
    Ok(Json(json!({})))
}

#[derive(Deserialize)]
struct Join {
    secret: String,
    request: JoinRequest,
}

async fn join(
    State(s): State<Shared>,
    UrlPath(circle): UrlPath<CircleId>,
    Json(b): Json<Join>,
) -> Reply {
    let token = random_secret().map_err(internal)?;
    let request = serde_json::to_string(&b.request).map_err(internal)?;
    let db = s.db();
    let tx = db.unchecked_transaction().map_err(internal)?;
    // Single use: the invite is consumed in the same transaction that registers the device.
    let used = tx
        .execute(
            "DELETE FROM invite WHERE circle = ?1 AND secret_hash = ?2 AND expires >= ?3",
            params![circle.to_string(), secret_hash(&b.secret), now()],
        )
        .map_err(internal)?;
    if used == 0 {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if count(&tx, circle, false)? >= MAX_PENDING {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    tx.execute(
        "INSERT INTO device (circle, id, token_hash, admin, active, request) VALUES (?1, ?2, ?3, 0, 0, ?4)",
        params![
            circle.to_string(),
            b.request.device.to_string(),
            secret_hash(&token),
            request
        ],
    )
    .map_err(|_| StatusCode::CONFLICT)?;
    tx.commit().map_err(internal)?;
    Ok(Json(json!({ "token": token })))
}

async fn pending(
    State(s): State<Shared>,
    UrlPath(circle): UrlPath<CircleId>,
    headers: HeaderMap,
) -> Result<Json<Vec<Pending>>, StatusCode> {
    let db = s.db();
    admin(&db, circle, &headers)?;
    let mut statement = db
        .prepare("SELECT request FROM device WHERE circle = ?1 AND active = 0")
        .map_err(internal)?;
    let rows = statement
        .query_map([circle.to_string()], |r| r.get::<_, String>(0))
        .map_err(internal)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(internal)?;
    rows.iter()
        .map(|r| {
            serde_json::from_str(r)
                .map(|request| Pending { request })
                .map_err(internal)
        })
        .collect::<Result<_, _>>()
        .map(Json)
}

/// Admin: the approved devices, to repair the member list after an answer that never arrived.
async fn devices(
    State(s): State<Shared>,
    UrlPath(circle): UrlPath<CircleId>,
    headers: HeaderMap,
) -> Result<Json<Vec<DeviceId>>, StatusCode> {
    let db = s.db();
    admin(&db, circle, &headers)?;
    let mut statement = db
        .prepare("SELECT id FROM device WHERE circle = ?1 AND active = 1")
        .map_err(internal)?;
    let rows = statement
        .query_map([circle.to_string()], |r| r.get::<_, String>(0))
        .map_err(internal)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(internal)?;
    rows.iter()
        .map(|id| id.parse().map_err(internal))
        .collect::<Result<_, _>>()
        .map(Json)
}

async fn activate(
    State(s): State<Shared>,
    UrlPath((circle, device)): UrlPath<(CircleId, DeviceId)>,
    headers: HeaderMap,
) -> Reply {
    let db = s.db();
    admin(&db, circle, &headers)?;
    if count(&db, circle, true)? >= MAX_DEVICES {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    let changed = db
        .execute(
            "UPDATE device SET active = 1, request = NULL WHERE circle = ?1 AND id = ?2 AND active = 0",
            params![circle.to_string(), device.to_string()],
        )
        .map_err(internal)?;
    if changed == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(Json(json!({ "epoch": bump(&db, circle)? })))
}

async fn remove(
    State(s): State<Shared>,
    UrlPath((circle, device)): UrlPath<(CircleId, DeviceId)>,
    headers: HeaderMap,
) -> Reply {
    let db = s.db();
    admin(&db, circle, &headers)?;
    // The admin's own device cannot be removed: the circle would have no one to manage it.
    let changed = db
        .execute(
            "DELETE FROM device WHERE circle = ?1 AND id = ?2 AND admin = 0",
            params![circle.to_string(), device.to_string()],
        )
        .map_err(internal)?;
    if changed == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(Json(json!({ "epoch": bump(&db, circle)? })))
}

#[derive(Deserialize)]
struct After {
    #[serde(default)]
    after: u64,
}

async fn pull(
    State(s): State<Shared>,
    UrlPath(circle): UrlPath<CircleId>,
    Query(q): Query<After>,
    headers: HeaderMap,
) -> Result<Json<Pulled>, StatusCode> {
    let db = s.db();
    member(&db, circle, &headers)?;
    let mut statement = db
        .prepare(
            "SELECT seq, sender, blob FROM op WHERE circle = ?1 AND seq > ?2 ORDER BY seq LIMIT ?3",
        )
        .map_err(internal)?;
    let rows = statement
        .query_map(
            params![circle.to_string(), q.after.cast_signed(), PAGE],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Vec<u8>>(2)?,
                ))
            },
        )
        .map_err(internal)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(internal)?;
    let ops = rows
        .into_iter()
        .map(|(seq, sender, blob)| {
            Ok(Sealed {
                seq: seq.cast_unsigned(),
                sender: sender.parse().map_err(internal)?,
                blob: B64.encode(blob),
            })
        })
        .collect::<Result<_, StatusCode>>()?;
    Ok(Json(Pulled {
        epoch: epoch(&db, circle)?,
        ops,
    }))
}

#[derive(Deserialize)]
struct Push {
    epoch: u64,
    blob: String,
}

async fn push(
    State(s): State<Shared>,
    UrlPath(circle): UrlPath<CircleId>,
    headers: HeaderMap,
    Json(b): Json<Push>,
) -> Reply {
    let blob = B64.decode(b.blob).map_err(|_| StatusCode::BAD_REQUEST)?;
    let db = s.db();
    let caller = member(&db, circle, &headers)?;
    if b.epoch != epoch(&db, circle)? {
        return Err(StatusCode::CONFLICT);
    }
    db.execute(
        "INSERT INTO op (circle, sender, blob) VALUES (?1, ?2, ?3)",
        params![circle.to_string(), caller.device.to_string(), blob],
    )
    .map_err(internal)?;
    Ok(Json(json!({ "seq": db.last_insert_rowid() })))
}
