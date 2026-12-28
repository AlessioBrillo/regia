//! The store: one SQLite database in the app's private directory (ADR-002). Every change is one transaction: the
//! object, its audit record and what the family must receive land together or not at all.
//!
//! Objects are kept as their [`Envelope`] JSON, the logical contract; the other columns only serve the queries. Until
//! 0.11 the store was a set of files: the first opening moves them in ([`crate::legacy`]).

use std::{
    path::Path,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use regia_domain::{
    Area, AreaId, AuditEvent, DeviceId, Envelope, Object, ObjectId, Source, SourceId, Task,
    TaskStatus,
};
use rusqlite::{Connection, OptionalExtension, Row, ToSql, params};
use serde::{Serialize, de::DeserializeOwned};
use uuid::Uuid;

use crate::{AppError, Op, SPESA, is_item, is_shared, storage};

pub(crate) const DB: &str = "regia.db";
const VERSION: i64 = 3;

const SCHEMA: &str = "
CREATE TABLE object (
    seq INTEGER PRIMARY KEY, kind TEXT NOT NULL, id TEXT NOT NULL, status TEXT, item INTEGER NOT NULL,
    shared INTEGER NOT NULL, json TEXT NOT NULL, UNIQUE (kind, id)) STRICT;
CREATE INDEX object_status ON object (kind, status, item);
CREATE INDEX object_shared ON object (shared) WHERE shared = 1;
-- What the person wrote, by source: a correction changes the note, never this (AR-06).
CREATE TABLE original (source TEXT PRIMARY KEY, text TEXT NOT NULL) STRICT, WITHOUT ROWID;
CREATE TABLE audit (
    seq INTEGER PRIMARY KEY, action TEXT NOT NULL, policy TEXT NOT NULL, at INTEGER NOT NULL, json TEXT NOT NULL) STRICT;
CREATE INDEX audit_action ON audit (action, policy);
CREATE INDEX audit_policy ON audit (policy);
-- The last state of a shared object this phone has seen, and the operations it has applied.
CREATE TABLE rev (object TEXT PRIMARY KEY, seq INTEGER NOT NULL, author TEXT NOT NULL) STRICT, WITHOUT ROWID;
CREATE TABLE seen (op TEXT PRIMARY KEY) STRICT, WITHOUT ROWID;
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT, WITHOUT ROWID;
";

/// Version 2: the words of each task, by the `seq` of its object. `secure-delete`: a deleted word leaves the index at once.
const WORDS: &str = "
CREATE VIRTUAL TABLE words USING fts5 (text, tokenize = 'unicode61 remove_diacritics 2');
INSERT INTO words (words, rank) VALUES ('secure-delete', 1);
";

/// Version 3: the shared objects deleted for good, so that a phone that was away does not bring them back.
const GONE: &str = "CREATE TABLE gone (object TEXT PRIMARY KEY) STRICT, WITHOUT ROWID;";

/// The open database. A clone is the same connection.
#[derive(Debug, Clone)]
pub(crate) struct Store(Arc<Mutex<Connection>>);

impl Store {
    /// Opens the database at `path`, creating it when missing.
    pub(crate) fn open(path: &Path) -> Result<Self, AppError> {
        let conn = Connection::open(path).map_err(sql)?;
        // The app and its background tasks may have a connection each.
        conn.busy_timeout(Duration::from_secs(10)).map_err(sql)?;
        // FULL: a change the person saw survives a power loss. `secure_delete`: what is deleted is overwritten.
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL; PRAGMA secure_delete = ON;",
        )
        .map_err(sql)?;
        let store = Self(Arc::new(Mutex::new(conn)));
        let tx = store.write()?;
        let version: i64 = tx
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(sql)?;
        match version {
            0 => tx.upgrade(&format!("{SCHEMA} {WORDS} {GONE}"))?,
            2 => tx.upgrade(GONE)?,
            1 => {
                tx.upgrade(&format!("{WORDS} {GONE}"))?;
                for e in tx.objects()? {
                    tx.put_envelope(&e)?;
                }
            }
            VERSION => {}
            newer => {
                return Err(AppError::Storage(format!(
                    "{DB} has version {newer}, made by a newer app"
                )));
            }
        }
        tx.commit()?;
        Ok(store)
    }

    /// A transaction that may change something. It is the only one until it ends, across the app's isolates.
    pub(crate) fn write(&self) -> Result<Tx<'_>, AppError> {
        self.begin("BEGIN IMMEDIATE")
    }

    /// A consistent view for reading.
    pub(crate) fn read(&self) -> Result<Tx<'_>, AppError> {
        self.begin("BEGIN")
    }

    /// Moves the journal into the database and empties it: what was deleted does not wait there to be overwritten.
    pub(crate) fn settle(&self) -> Result<(), AppError> {
        let conn = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
            .map_err(sql)
    }

    fn begin(&self, how: &str) -> Result<Tx<'_>, AppError> {
        // A panic while the lock was held rolled its transaction back: the connection is still good.
        let conn = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        conn.execute_batch(how).map_err(sql)?;
        Ok(Tx { conn, open: true })
    }
}

/// A transaction: dropped without [`Tx::commit`], it changes nothing.
pub(crate) struct Tx<'a> {
    conn: MutexGuard<'a, Connection>,
    open: bool,
}

impl Drop for Tx<'_> {
    fn drop(&mut self) {
        if self.open {
            // Nothing to do if this fails: SQLite has already rolled back, or will when the connection closes.
            let _ = self.conn.execute_batch("ROLLBACK");
        }
    }
}

impl Tx<'_> {
    pub(crate) fn commit(mut self) -> Result<(), AppError> {
        self.conn.execute_batch("COMMIT").map_err(sql)?;
        self.open = false;
        Ok(())
    }

    fn upgrade(&self, schema: &str) -> Result<(), AppError> {
        self.conn
            .execute_batch(&format!("{schema} PRAGMA user_version = {VERSION};"))
            .map_err(sql)
    }

    /// Stores `object`, in place of the one with its id if there is one.
    pub(crate) fn put(&self, object: Object) -> Result<(), AppError> {
        self.put_envelope(&crate::envelope(object)?)
    }

    pub(crate) fn put_envelope(&self, e: &Envelope) -> Result<(), AppError> {
        let (kind, id) = match e.object() {
            Object::Circle(o) => ("circle", o.id.to_string()),
            Object::Area(o) => ("area", o.id.to_string()),
            Object::Person(o) => ("person", o.header.id.to_string()),
            Object::Source(o) => ("source", o.id.to_string()),
            Object::Task(o) => ("task", o.header.id.to_string()),
            Object::Event(o) => ("event", o.header.id.to_string()),
            Object::Document(o) => ("document", o.header.id.to_string()),
            _ => {
                return Err(AppError::Storage(
                    "an object the app does not store".to_owned(),
                ));
            }
        };
        let (status, item, shared) = match e.object() {
            Object::Task(t) => {
                let spesa = self.spesa()?;
                let shared = is_shared(t, spesa);
                (Some(status(t.status)), is_item(t, spesa), shared)
            }
            _ => (None, false, false),
        };
        let seq: i64 = self
            .conn
            .prepare_cached(
                "INSERT INTO object (kind, id, status, item, shared, json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT (kind, id) DO UPDATE SET status = ?3, item = ?4, shared = ?5, json = ?6
                 RETURNING seq",
            )
            .and_then(|mut s| {
                let row = params![kind, id, status, item, shared, json(e)?];
                s.query_row(row, |r| r.get(0))
            })
            .map_err(sql)?;
        if let Object::Task(t) = e.object() {
            // Found by the words it has now and by the ones it was first said with.
            let said = match t.title.provenance.sources().next() {
                Some(s) => self.original(s.source)?.unwrap_or_default(),
                None => String::new(),
            };
            let text = format!("{}\n{said}", t.title.value);
            self.run("DELETE FROM words WHERE rowid = ?1", &[&seq])?;
            self.run(
                "INSERT INTO words (rowid, text) VALUES (?1, ?2)",
                &[&seq, &text],
            )?;
        }
        Ok(())
    }

    /// The tasks that have a word beginning with each of `beginnings`, which are letters and digits only.
    pub(crate) fn search(&self, beginnings: &[String]) -> Result<Vec<Task>, AppError> {
        let all: Vec<String> = beginnings.iter().map(|w| format!("\"{w}\"*")).collect();
        self.tasks(
            "seq IN (SELECT rowid FROM words WHERE words MATCH ?1)",
            &[&all.join(" ")],
        )
    }

    /// Every object, in the order they were first stored.
    pub(crate) fn objects(&self) -> Result<Vec<Envelope>, AppError> {
        self.rows("SELECT seq, json FROM object ORDER BY seq", &[])
    }

    pub(crate) fn is_empty(&self) -> Result<bool, AppError> {
        self.exists("SELECT 1 FROM object", &[]).map(|e| !e)
    }

    pub(crate) fn task(&self, id: ObjectId) -> Result<Option<Task>, AppError> {
        self.tasks("id = ?1", &[&id.to_string()])
            .map(|mut t| t.pop())
    }

    /// Tasks that match `filter`, a condition on the columns of `object`, in the order they were first stored.
    pub(crate) fn tasks(&self, filter: &str, with: &[&dyn ToSql]) -> Result<Vec<Task>, AppError> {
        let found: Vec<Envelope> = self.rows(
            &format!("SELECT seq, json FROM object WHERE kind = 'task' AND {filter} ORDER BY seq"),
            with,
        )?;
        Ok(found
            .into_iter()
            .filter_map(|e| match e.into_object() {
                Object::Task(t) => Some(t),
                _ => None,
            })
            .collect())
    }

    /// The last `most` notes closed by `op`: done, bought or discarded, from one instant and before another (Unix seconds),
    /// newest first, each with the record of the last time.
    pub(crate) fn closed(
        &self,
        op: Op,
        from: i64,
        before: i64,
        most: usize,
    ) -> Result<Vec<(Task, AuditEvent)>, AppError> {
        // With `max()`, SQLite takes the other columns from the row that has it.
        let mut s = self
            .conn
            .prepare_cached(
                "SELECT o.seq, o.json, a.seq, a.json, max(a.at) AS last FROM object o
                 JOIN audit a ON a.action = o.id AND a.policy = ?1
                 WHERE o.kind = 'task' AND o.status = ?6 AND o.item = ?3
                 GROUP BY o.id HAVING last >= ?4 AND last < ?5 ORDER BY last DESC LIMIT ?2",
            )
            .map_err(sql)?;
        let rows = s
            .query_map(
                params![
                    op.policy_version(),
                    i64::try_from(most).unwrap_or(i64::MAX),
                    op == Op::Bought,
                    from,
                    before,
                    status(if op == Op::Cancel {
                        TaskStatus::Cancelled
                    } else {
                        TaskStatus::Done
                    })
                ],
                |r| Ok((parse::<Envelope>(r, 0), parse::<AuditEvent>(r, 2))),
            )
            .map_err(sql)?;
        let mut done = Vec::new();
        for row in rows {
            let (e, a) = row.map_err(sql)?;
            if let Object::Task(t) = e?.into_object() {
                done.push((t, a?));
            }
        }
        Ok(done)
    }

    pub(crate) fn source(&self, id: SourceId) -> Result<Option<Source>, AppError> {
        let found: Vec<Envelope> = self.rows(
            "SELECT seq, json FROM object WHERE kind = 'source' AND id = ?1",
            &[&id.to_string()],
        )?;
        Ok(found.into_iter().find_map(|e| match e.into_object() {
            Object::Source(s) => Some(s),
            _ => None,
        }))
    }

    /// The shopping list's area, once something was filed there.
    pub(crate) fn spesa(&self) -> Result<Option<AreaId>, AppError> {
        let areas: Vec<Envelope> =
            self.rows("SELECT seq, json FROM object WHERE kind = 'area'", &[])?;
        Ok(areas.iter().find_map(|e| match e.object() {
            Object::Area(a) if a.name == SPESA => Some(a.id),
            _ => None,
        }))
    }

    /// The shopping list's area, created on first use.
    pub(crate) fn spesa_or_new(&self) -> Result<AreaId, AppError> {
        if let Some(id) = self.spesa()? {
            return Ok(id);
        }
        let id = AreaId::new();
        self.put(Object::Area(Area {
            id,
            name: SPESA.to_owned(),
            parent: None,
        }))?;
        Ok(id)
    }

    /// Keeps what the person wrote. The first text of a source stays.
    pub(crate) fn put_original(&self, source: &str, text: &str) -> Result<(), AppError> {
        self.run(
            "INSERT OR IGNORE INTO original (source, text) VALUES (?1, ?2)",
            &[&source, &text],
        )
    }

    pub(crate) fn original(&self, source: SourceId) -> Result<Option<String>, AppError> {
        self.conn
            .prepare_cached("SELECT text FROM original WHERE source = ?1")
            .and_then(|mut s| s.query_row([source.to_string()], |r| r.get(0)).optional())
            .map_err(sql)
    }

    pub(crate) fn originals(&self) -> Result<Vec<(String, String)>, AppError> {
        self.conn
            .prepare_cached("SELECT source, text FROM original ORDER BY source")
            .and_then(|mut s| {
                s.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)
    }

    pub(crate) fn add_audit(&self, a: &AuditEvent) -> Result<(), AppError> {
        self.conn
            .prepare_cached("INSERT INTO audit (action, policy, at, json) VALUES (?1, ?2, ?3, ?4)")
            .and_then(|mut s| {
                s.execute(params![
                    a.action().to_string(),
                    a.policy_version().as_str(),
                    a.at().0.unix_timestamp(),
                    json(a)?
                ])
            })
            .map(|_| ())
            .map_err(sql)
    }

    /// Deletes for good the tasks discarded before `limit` (Unix seconds). Returns how many.
    pub(crate) fn empty_bin(&self, limit: i64) -> Result<usize, AppError> {
        let old: Vec<Envelope> = self.rows(
            "SELECT seq, json FROM object o WHERE kind = 'task' AND status = 'cancelled' AND (
                 SELECT max(at) FROM audit WHERE action = o.id AND policy IN (?1, ?2)) < ?3",
            &[
                &Op::Cancel.policy_version(),
                &Op::File.policy_version(),
                &limit,
            ],
        )?;
        for e in &old {
            if let Object::Task(t) = e.object() {
                self.forget(t)?;
            }
        }
        Ok(old.len())
    }

    /// Deletes a task for good: its text, its words in the index and what only it cited. The audit, which has no
    /// content, stays, and so does the id of a shared one.
    pub(crate) fn forget(&self, t: &Task) -> Result<(), AppError> {
        let id = t.header.id.to_string();
        if is_shared(t, self.spesa()?) {
            self.set_gone(t.header.id)?;
        }
        self.run(
            "DELETE FROM words WHERE rowid = (SELECT seq FROM object WHERE kind = 'task' AND id = ?1)",
            &[&id],
        )?;
        self.run("DELETE FROM object WHERE kind = 'task' AND id = ?1", &[&id])?;
        self.run("DELETE FROM rev WHERE object = ?1", &[&id])?;
        for r in t.title.provenance.sources() {
            let source = r.source.to_string();
            // Items made from one note cite the same source: it goes with the last of them.
            let cited = "SELECT 1 FROM object WHERE kind = 'task' AND instr(json, ?1) > 0";
            if !self.exists(cited, &[&source])? {
                self.run(
                    "DELETE FROM object WHERE kind = 'source' AND id = ?1",
                    &[&source],
                )?;
                self.run("DELETE FROM original WHERE source = ?1", &[&source])?;
            }
        }
        Ok(())
    }

    pub(crate) fn set_gone(&self, id: ObjectId) -> Result<(), AppError> {
        self.run(
            "INSERT OR IGNORE INTO gone (object) VALUES (?1)",
            &[&id.to_string()],
        )
    }

    pub(crate) fn is_gone(&self, id: ObjectId) -> Result<bool, AppError> {
        self.exists("SELECT 1 FROM gone WHERE object = ?1", &[&id.to_string()])
    }

    /// The shared objects deleted for good.
    pub(crate) fn gone(&self) -> Result<Vec<ObjectId>, AppError> {
        let ids: Vec<String> = self
            .conn
            .prepare_cached("SELECT object FROM gone")
            .and_then(|mut s| s.query_map([], |r| r.get(0))?.collect::<Result<_, _>>())
            .map_err(sql)?;
        ids.iter()
            .map(|id| id.parse().map_err(|_| corrupt(0)))
            .collect()
    }

    /// The whole audit, oldest first.
    pub(crate) fn audit(&self) -> Result<Vec<AuditEvent>, AppError> {
        self.rows("SELECT seq, json FROM audit ORDER BY seq", &[])
    }

    /// The audit of one object, oldest first.
    pub(crate) fn audit_of(&self, id: ObjectId) -> Result<Vec<AuditEvent>, AppError> {
        self.rows(
            "SELECT seq, json FROM audit WHERE action = ?1 ORDER BY seq",
            &[&id.to_string()],
        )
    }

    /// The records of two operations, oldest first.
    pub(crate) fn audit_with(&self, one: Op, other: Op) -> Result<Vec<AuditEvent>, AppError> {
        self.rows(
            "SELECT seq, json FROM audit WHERE policy IN (?1, ?2) ORDER BY seq",
            &[&one.policy_version(), &other.policy_version()],
        )
    }

    /// The relay order of the last state seen of a shared object, and who made it.
    pub(crate) fn rev(&self, id: ObjectId) -> Result<Option<(u64, DeviceId)>, AppError> {
        let found: Option<(i64, String)> = self
            .conn
            .prepare_cached("SELECT seq, author FROM rev WHERE object = ?1")
            .and_then(|mut s| {
                s.query_row([id.to_string()], |r| Ok((r.get(0)?, r.get(1)?)))
                    .optional()
            })
            .map_err(sql)?;
        found
            .map(|(seq, author)| {
                let author = author.parse().map_err(|_| corrupt(0))?;
                Ok((seq.cast_unsigned(), author))
            })
            .transpose()
    }

    pub(crate) fn set_rev(&self, id: &str, seq: u64, author: &str) -> Result<(), AppError> {
        self.run(
            "INSERT OR REPLACE INTO rev (object, seq, author) VALUES (?1, ?2, ?3)",
            &[&id, &seq.cast_signed(), &author],
        )
    }

    /// Records operation `id`; false when it was already there.
    pub(crate) fn first_seen(&self, id: Uuid) -> Result<bool, AppError> {
        self.conn
            .prepare_cached("INSERT OR IGNORE INTO seen (op) VALUES (?1)")
            .and_then(|mut s| s.execute([id.to_string()]))
            .map(|n| n == 1)
            .map_err(sql)
    }

    /// The value stored under `key`.
    pub(crate) fn meta<T: DeserializeOwned>(
        &self,
        key: &'static str,
    ) -> Result<Option<T>, AppError> {
        let text: Option<String> = self
            .conn
            .prepare_cached("SELECT value FROM meta WHERE key = ?1")
            .and_then(|mut s| s.query_row([key], |r| r.get(0)).optional())
            .map_err(sql)?;
        text.map(|t| serde_json::from_str(&t))
            .transpose()
            .map_err(|_| AppError::Corrupt { file: key, line: 1 })
    }

    pub(crate) fn set_meta<T: Serialize>(&self, key: &str, value: &T) -> Result<(), AppError> {
        self.run(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)",
            &[&key, &json(value).map_err(sql)?],
        )
    }

    /// Forgets the family: its keys, and what was seen of it. The notes stay.
    pub(crate) fn forget_family(&self) -> Result<(), AppError> {
        self.conn
            .execute_batch(
                "DELETE FROM meta WHERE key = 'family'; DELETE FROM rev; DELETE FROM seen;",
            )
            .map_err(sql)
    }

    fn exists(&self, query: &str, with: &[&dyn ToSql]) -> Result<bool, AppError> {
        self.conn
            .prepare_cached(query)
            .and_then(|mut s| s.exists(with))
            .map_err(sql)
    }

    fn run(&self, statement: &str, with: &[&dyn ToSql]) -> Result<(), AppError> {
        self.conn
            .prepare_cached(statement)
            .and_then(|mut s| s.execute(with))
            .map(|_| ())
            .map_err(sql)
    }

    /// The rows of a query whose columns are `seq, json`. An unreadable one is an error, never left out.
    fn rows<T: DeserializeOwned>(
        &self,
        query: &str,
        with: &[&dyn ToSql],
    ) -> Result<Vec<T>, AppError> {
        let mut s = self.conn.prepare_cached(query).map_err(sql)?;
        let rows = s.query_map(with, |r| Ok(parse(r, 0))).map_err(sql)?;
        rows.map(|r| r.map_err(sql)?).collect()
    }
}

/// The JSON in the column after `seq`.
fn parse<T: DeserializeOwned>(r: &Row<'_>, seq: usize) -> Result<T, AppError> {
    let text: String = r.get(seq + 1).map_err(sql)?;
    let line = || r.get::<_, i64>(seq).map_or(0, i64::cast_unsigned);
    serde_json::from_str(&text).map_err(|_| corrupt(line()))
}

fn corrupt(seq: u64) -> AppError {
    AppError::Corrupt {
        file: DB,
        line: usize::try_from(seq).unwrap_or(usize::MAX),
    }
}

fn json<T: Serialize>(value: &T) -> rusqlite::Result<String> {
    serde_json::to_string(value).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))
}

/// The column of a task's status, for `WHERE`.
pub(crate) const fn status(s: TaskStatus) -> &'static str {
    match s {
        TaskStatus::Open => "open",
        TaskStatus::Done => "done",
        // Also any status a later contract adds: it is not open and not done.
        _ => "cancelled",
    }
}

/// The message names the statement at most, never a value.
#[allow(clippy::needless_pass_by_value)]
fn sql(e: rusqlite::Error) -> AppError {
    storage(DB, &e)
}
