//! The blind relay (MVP-3 trial, outside ADR-006): it keeps which devices are in a circle and an ordered log of
//! ciphertext. It never sees a key, a name or any content, and it logs nothing about a request.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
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
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};

/// Largest request: a sealed snapshot chunk.
const MAX_BODY: usize = 1024 * 1024;
/// Operations per pull.
const PAGE: u32 = 100;
/// Requests per minute of one device. A family makes a few dozen.
const PER_DEVICE: u32 = 300;
/// Requests per minute of everyone without a device token, together: creating, joining, and strangers.
const PER_STRANGERS: u32 = 120;
/// A circle nobody has used for this long is deleted (owner decision, 2026-12-24).
const UNUSED_DAYS: i64 = 365;
/// Daily copies kept next to the database, one per weekday.
const COPIES: i64 = 7;
/// How far a restored copy moves on: past every number a phone may have seen after the copy was made.
const JUMP: i64 = 1_000_000_000;
/// An invite is usable for this long.
const INVITE_SECONDS: i64 = 48 * 3600;
/// Unapproved devices a circle can hold.
const MAX_PENDING: u32 = 5;
/// Approved devices of a circle (the trial bound of ADR-004).
const MAX_DEVICES: u32 = 5;

struct Inner {
    db: Mutex<Connection>,
    path: PathBuf,
    create_key_hash: String,
    window: Mutex<Window>,
    /// The last daily clean-up or copy failed.
    daily_failed: AtomicBool,
}

/// The requests of the current minute, and the last day the daily work was done.
struct Window {
    start: Instant,
    strangers: u32,
    /// Only tokens in the database get an entry, so a stranger cannot make it grow.
    devices: HashMap<String, u32>,
    day: i64,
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
    let path = db.to_owned();
    let db = Connection::open(db)?;
    // `secure_delete`: what is deleted is overwritten, not only unlinked.
    db.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA secure_delete = ON;
         CREATE TABLE IF NOT EXISTS circle (id TEXT PRIMARY KEY, epoch INTEGER NOT NULL,
             seen INTEGER NOT NULL DEFAULT 0);
         CREATE TABLE IF NOT EXISTS device (circle TEXT, id TEXT, token_hash TEXT NOT NULL UNIQUE,
             admin INTEGER NOT NULL, active INTEGER NOT NULL, request TEXT, PRIMARY KEY (circle, id));
         CREATE TABLE IF NOT EXISTS invite (circle TEXT, secret_hash TEXT, expires INTEGER NOT NULL,
             PRIMARY KEY (circle, secret_hash));
         CREATE TABLE IF NOT EXISTS op (seq INTEGER PRIMARY KEY AUTOINCREMENT, circle TEXT NOT NULL,
             sender TEXT NOT NULL, blob BLOB NOT NULL);
         CREATE INDEX IF NOT EXISTS op_circle ON op (circle, seq);",
    )?;
    // A database made before `seen` existed: its circles count as used today.
    let dated: bool = db.query_row(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info('circle') WHERE name = 'seen')",
        [],
        |r| r.get(0),
    )?;
    if !dated {
        db.execute_batch("ALTER TABLE circle ADD COLUMN seen INTEGER NOT NULL DEFAULT 0")?;
    }
    db.execute("UPDATE circle SET seen = ?1 WHERE seen = 0", [today()])?;
    let state = Arc::new(Inner {
        db: Mutex::new(db),
        path,
        create_key_hash: secret_hash(create_key),
        window: Mutex::new(Window {
            start: Instant::now(),
            strangers: 0,
            devices: HashMap::new(),
            day: 0,
        }),
        daily_failed: AtomicBool::new(false),
    });
    Ok(Router::new()
        .route("/v1/circles", post(create))
        .route("/v1/circles/{circle}", delete(delete_circle))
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
        // After the limit: a flood of strangers must not look like a relay that is down.
        .route("/health", get(health))
        .with_state(state))
}

/// Each device has its own allowance, so that neither a stranger nor another family can use up someone's.
/// `shortcut:` strangers share one, so a flood can delay who is joining; limit by address in the proxy if it happens.
async fn limit(State(s): State<Shared>, req: Request, next: Next) -> Result<Response, StatusCode> {
    let device = match bearer(req.headers()) {
        Ok(hash) => s
            .db()
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM device WHERE token_hash = ?1)",
                [&hash],
                |r| r.get::<_, bool>(0),
            )
            .map_err(internal)?
            .then_some(hash),
        Err(_) => None,
    };
    let new_day = {
        let mut w = s.window.lock().unwrap_or_else(PoisonError::into_inner);
        if w.start.elapsed().as_secs() >= 60 {
            w.start = Instant::now();
            w.strangers = 0;
            w.devices.clear();
        }
        let (used, most) = match device {
            Some(hash) => (w.devices.entry(hash).or_default(), PER_DEVICE),
            None => (&mut w.strangers, PER_STRANGERS),
        };
        *used += 1;
        if *used > most {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        std::mem::replace(&mut w.day, today()) != today()
    };
    if new_day {
        let failed = daily(&s.db(), &s.path, today()).is_err();
        s.daily_failed.store(failed, Ordering::Relaxed);
        if failed {
            // Nothing about any request: only that the operator has to look at the disk.
            eprintln!("regia-relay: the daily clean-up or copy failed");
        }
    }
    Ok(next.run(req).await)
}

/// For the operator's monitor: 200 when the database answers and the last daily work succeeded, 503 otherwise.
/// A status and nothing else: no count, no circle, no time.
async fn health(State(s): State<Shared>) -> StatusCode {
    let read = s
        .db()
        .query_row("SELECT EXISTS (SELECT 1 FROM circle)", [], |r| {
            r.get::<_, bool>(0)
        });
    if read.is_ok() && !s.daily_failed.load(Ordering::Relaxed) {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    }
}

/// Keeps a copy for a week, then deletes the circles nobody uses any more. The copy comes first: a clock set wrong
/// makes every circle look abandoned.
fn daily(db: &Connection, path: &Path, today: i64) -> Result<(), Box<dyn std::error::Error>> {
    let named = |end: &str| {
        let mut name = path.as_os_str().to_owned();
        name.push(format!(".copy-{}{end}", today.rem_euclid(COPIES)));
        PathBuf::from(name)
    };
    // Written aside and renamed: a copy is whole or it is last week's.
    let partial = named(".partial");
    if partial.exists() {
        std::fs::remove_file(&partial)?;
    }
    db.execute("VACUUM INTO ?1", [partial.to_string_lossy()])?;
    std::fs::rename(partial, named(""))?;
    let unused: Vec<String> = db
        .prepare("SELECT id FROM circle WHERE seen < ?1")?
        .query_map([today - UNUSED_DAYS], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    for id in unused {
        erase(db, &id)?;
    }
    Ok(())
}

/// Removes everything the relay has about a circle.
fn erase(db: &Connection, circle: &str) -> rusqlite::Result<usize> {
    let tx = db.unchecked_transaction()?;
    for sql in [
        "DELETE FROM op WHERE circle = ?1",
        "DELETE FROM invite WHERE circle = ?1",
        "DELETE FROM device WHERE circle = ?1",
    ] {
        tx.execute(sql, [circle])?;
    }
    let found = tx.execute("DELETE FROM circle WHERE id = ?1", [circle])?;
    tx.commit()?;
    Ok(found)
}

/// Puts a daily copy in place as the database at `db`, which must not exist.
///
/// Phones have seen numbers the copy does not know, and would skip new operations that reused them; so the order
/// jumps past them all. The membership moves on too: the admin's phone sees it, publishes the state again, and removes
/// again whom it had removed after the copy was made.
///
/// # Errors
///
/// When `db` exists, or the copy cannot be read or written.
pub fn restore(copy: &Path, db: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if db.exists() {
        return Err("the database exists: move it away first".into());
    }
    // Made aside and renamed: an interrupted restore must not leave a database that looks good and never jumped.
    let mut aside = db.as_os_str().to_owned();
    aside.push(".restoring");
    let aside = PathBuf::from(aside);
    if aside.exists() {
        std::fs::remove_file(&aside)?;
    }
    // Through SQLite, so that a copy taken with its journal is read whole; never creates a missing one.
    Connection::open_with_flags(copy, OpenFlags::SQLITE_OPEN_READ_WRITE)?
        .execute("VACUUM INTO ?1", [aside.to_string_lossy()])?;
    Connection::open(&aside)?.execute_batch(&format!(
        "BEGIN;
         INSERT INTO sqlite_sequence (name, seq)
             SELECT 'op', 0 WHERE NOT EXISTS (SELECT 1 FROM sqlite_sequence WHERE name = 'op');
         UPDATE sqlite_sequence SET seq = seq + {JUMP} WHERE name = 'op';
         UPDATE circle SET epoch = epoch + {JUMP};
         COMMIT;"
    ))?;
    std::fs::rename(aside, db)?;
    Ok(())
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
    // The day only, and only the last one.
    db.execute(
        "UPDATE circle SET seen = ?2 WHERE id = ?1 AND seen < ?2",
        params![circle.to_string(), today()],
    )
    .map_err(internal)?;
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

/// Days since 1970.
fn today() -> i64 {
    now() / (24 * 3600)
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
        "INSERT INTO circle (id, epoch, seen) VALUES (?1, 1, ?2)",
        params![b.circle.to_string(), today()],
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

/// Admin: the circle and everything in it. The copies of the last days forget it as they are replaced.
async fn delete_circle(
    State(s): State<Shared>,
    UrlPath(circle): UrlPath<CircleId>,
    headers: HeaderMap,
) -> Reply {
    let db = s.db();
    admin(&db, circle, &headers)?;
    erase(&db, &circle.to_string()).map_err(internal)?;
    Ok(Json(json!({})))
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::io::{Read as _, Write as _};

    use super::*;

    /// The status and the body of a GET.
    async fn get(at: std::net::SocketAddr, path: &'static str) -> (String, String) {
        tokio::task::spawn_blocking(move || {
            let mut c = std::net::TcpStream::connect(at).unwrap();
            write!(
                c,
                "GET {path} HTTP/1.1\r\nhost: x\r\nconnection: close\r\n\r\n"
            )
            .unwrap();
            let mut all = String::new();
            c.read_to_string(&mut all).unwrap();
            let (head, body) = all.split_once("\r\n\r\n").unwrap();
            (head[9..12].to_owned(), body.to_owned())
        })
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn health_tells_a_failed_copy_and_survives_a_flood() {
        let dir = std::env::temp_dir().join(format!("regia-relay-health-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (name, broken) in [("good", false), ("bad", true)] {
            let dir = dir.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            if broken {
                // A folder where the copy has to be written.
                for day in 0..COPIES {
                    std::fs::create_dir(dir.join(format!("relay.db.copy-{day}.partial"))).unwrap();
                }
            }
            let app = app(&dir.join("relay.db"), "k").unwrap();
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let at = listener.local_addr().unwrap();
            tokio::spawn(async move { axum::serve(listener, app).await });
            assert_eq!(get(at, "/health").await, ("200".into(), String::new()));
            // The first request of the day does the daily work.
            for _ in 0..PER_STRANGERS {
                assert_eq!(get(at, "/v1/circles").await.0, "405");
            }
            assert_eq!(get(at, "/v1/circles").await.0, "429");
            let expected = if broken { "503" } else { "200" };
            assert_eq!(get(at, "/health").await, (expected.into(), String::new()));
        }
    }

    #[test]
    fn the_daily_work_deletes_only_unused_circles_and_keeps_a_copy() {
        let dir = std::env::temp_dir().join(format!("regia-relay-daily-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("relay.db");
        // A database from before `seen`: opening it must not make its circle look abandoned.
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "CREATE TABLE circle (id TEXT PRIMARY KEY, epoch INTEGER NOT NULL);
                 INSERT INTO circle VALUES ('old', 1);",
            )
            .unwrap();
        let _ = app(&path, "k").unwrap();
        let db = Connection::open(&path).unwrap();
        let now = today();
        db.execute(
            "INSERT INTO circle VALUES ('left', 1, ?1), ('kept', 1, ?1 + 1)",
            [now - UNUSED_DAYS - 1],
        )
        .unwrap();
        for id in ["left", "kept"] {
            db.execute(
                "INSERT INTO op (circle, sender, blob) VALUES (?1, 'd', x'00')",
                [id],
            )
            .unwrap();
        }
        let ids = |db: &Connection, sql: &str| -> Vec<String> {
            db.prepare(sql)
                .unwrap()
                .query_map([], |r| r.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap()
        };
        let copy = dir.join(format!("relay.db.copy-{}", now.rem_euclid(COPIES)));
        daily(&db, &path, now).unwrap();
        assert_eq!(
            ids(
                &Connection::open(&copy).unwrap(),
                "SELECT id FROM circle ORDER BY id"
            ),
            ["kept", "left", "old"],
            "what is deleted today is still in today's copy"
        );
        // The copy of the same weekday is replaced.
        daily(&db, &path, now).unwrap();
        for db in [&db, &Connection::open(&copy).unwrap()] {
            assert_eq!(
                ids(db, "SELECT id FROM circle ORDER BY id"),
                ["kept", "old"]
            );
            assert_eq!(ids(db, "SELECT circle FROM op"), ["kept"]);
        }
        assert!(restore(&path, &path).is_err(), "never over a database");

        // What an interrupted restore left behind does not stop the next one.
        let back = dir.join("back.db");
        std::fs::write(dir.join("back.db.restoring"), "half").unwrap();
        restore(&copy, &back).unwrap();
        let epochs = ids(
            &Connection::open(&back).unwrap(),
            "SELECT CAST(epoch AS TEXT) FROM circle",
        );
        assert_eq!(epochs, [(JUMP + 1).to_string(), (JUMP + 1).to_string()]);
        assert!(!dir.join("back.db.restoring").exists());
    }
}
