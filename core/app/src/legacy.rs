//! The files the store was made of until 0.11, moved into the database at the first opening after the update.
//!
//! Everything is read and checked first; the database is filled aside, compared with what was read and renamed into
//! place. Until then the files are untouched, and an interrupted move starts again. Then the files wait in `legacy/`
//! for 30 days. An unreadable line stops the move: it is never dropped.

use std::{
    collections::{BTreeMap, HashSet},
    fs, io,
    path::Path,
    time::Duration,
};

use regia_domain::{AuditEvent, Envelope, Locator, Object, ObjectId};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{
    AppError, BACKUP, FAMILY, IDENTITY, Identity, Op, storage,
    store::{DB, Store, Tx},
};

const FILES: [&str; 5] = [
    "identity.json",
    "objects.jsonl",
    "audit.jsonl",
    "family.json",
    "backup.json",
];
const ASIDE: &str = "legacy";
const KEPT: Duration = Duration::from_hours(30 * 24);

/// Moves the old files in, if this is the first opening since the update, and clears what is no longer needed.
pub(crate) fn move_in(dir: &Path) -> Result<(), AppError> {
    let db = dir.join(DB);
    let there = |name: &&str| dir.join(name).exists();
    if !db.exists() && FILES.iter().any(there) {
        let temp = dir.join("regia.db.new");
        for end in ["", "-wal", "-shm"] {
            let _ = fs::remove_file(dir.join(format!("regia.db.new{end}")));
        }
        fill(dir, &Store::open(&temp)?)?;
        // The connection is closed: its journal is in the file now, which was synced.
        fs::rename(&temp, &db).map_err(|e| storage(DB, &e))?;
        #[cfg(unix)]
        fs::File::open(dir)
            .and_then(|d| d.sync_all())
            .map_err(|e| storage(DB, &e))?;
    }
    let aside = dir.join(ASIDE);
    if db.exists() {
        for name in FILES.iter().filter(|n| there(n)) {
            fs::create_dir_all(&aside)
                .and_then(|()| fs::rename(dir.join(name), aside.join(name)))
                .map_err(|e| storage(name, &e))?;
        }
    }
    let old = fs::metadata(&aside)
        .and_then(|m| m.modified())
        .is_ok_and(|t| t.elapsed().is_ok_and(|age| age > KEPT));
    if old {
        // Tried again at the next opening if it fails: nothing depends on it.
        let _ = fs::remove_dir_all(&aside);
    }
    Ok(())
}

fn fill(dir: &Path, store: &Store) -> Result<(), AppError> {
    let objects: Vec<Envelope> = lines(&text(dir, "objects.jsonl")?, "objects.jsonl")?;
    let audit: Vec<AuditEvent> = lines(&text(dir, "audit.jsonl")?, "audit.jsonl")?;
    let Some(identity) = one::<Identity>(dir, "identity.json")? else {
        return Err(AppError::Storage(
            "identity.json is missing but notes exist; restore it instead of starting over"
                .to_owned(),
        ));
    };
    let tx = store.write()?;
    tx.set_meta(IDENTITY, &identity)?;
    if let Some(setup) = one::<Value>(dir, "backup.json")? {
        tx.set_meta(BACKUP, &setup)?;
    }
    if let Some(mut family) = one::<Value>(dir, "family.json")? {
        let bad = || AppError::Corrupt {
            file: "family.json",
            line: 1,
        };
        let state = family.as_object_mut().ok_or_else(bad)?;
        let revs = state.remove("revs").ok_or_else(bad)?;
        for (id, rev) in revs.as_object().ok_or_else(bad)? {
            let seq = rev["seq"].as_u64().ok_or_else(bad)?;
            tx.set_rev(id, seq, rev["author"].as_str().ok_or_else(bad)?)?;
        }
        let seen = state.remove("seen").ok_or_else(bad)?;
        for id in seen.as_array().ok_or_else(bad)? {
            let id = id.as_str().and_then(|s| s.parse().ok()).ok_or_else(bad)?;
            tx.first_seen(id)?;
        }
        tx.set_meta(FAMILY, &family)?;
        crate::family::check(&tx).map_err(|_| bad())?;
    }
    put_all(&tx, &objects, &audit, None)?;

    let sorted = |all: &[Envelope]| {
        let mut all: Vec<String> = all
            .iter()
            .filter_map(|e| serde_json::to_string(e).ok())
            .collect();
        all.sort_unstable();
        all
    };
    if sorted(&tx.objects()?) != sorted(&objects) || tx.audit()? != audit {
        return Err(AppError::Storage(
            "the notes moved to the database are not the same; the files are kept".to_owned(),
        ));
    }
    tx.commit()
}

/// Fills an empty store. `originals` is what each source said; when unknown, it is read from the notes nobody corrected.
pub(crate) fn put_all(
    tx: &Tx<'_>,
    objects: &[Envelope],
    audit: &[AuditEvent],
    originals: Option<&BTreeMap<String, String>>,
) -> Result<(), AppError> {
    // An item is recognised by its area, so the areas go first.
    let area = |e: &&Envelope| matches!(e.object(), Object::Area(_));
    for e in objects.iter().filter(area) {
        tx.put_envelope(e)?;
    }
    // What was first said before the notes, which are found by it.
    for (source, text) in originals.into_iter().flatten() {
        tx.put_original(source, text)?;
    }
    for e in objects.iter().filter(|e| !area(e)) {
        tx.put_envelope(e)?;
    }
    for a in audit {
        tx.add_audit(a)?;
    }
    if originals.is_some() {
        return Ok(());
    }
    let corrected: HashSet<ObjectId> = audit
        .iter()
        .filter(|a| a.policy_version().as_str() == Op::Edit.policy_version())
        .map(|a| *a.action())
        .collect();
    for e in objects {
        let Object::Task(t) = e.object() else {
            continue;
        };
        let length = u32::try_from(t.title.value.chars().count()).unwrap_or(u32::MAX);
        let whole = Some(Locator::CharSpan {
            start: 0,
            end: length,
        });
        if let Some(r) = t.title.provenance.sources().next()
            && r.locator == whole
            && !corrected.contains(&t.header.id)
        {
            tx.put_original(&r.source.to_string(), &t.title.value)?;
        }
    }
    Ok(())
}

fn text(dir: &Path, file: &'static str) -> Result<String, AppError> {
    match fs::read_to_string(dir.join(file)) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(storage(file, &e)),
    }
}

fn one<T: DeserializeOwned>(dir: &Path, file: &'static str) -> Result<Option<T>, AppError> {
    let text = text(dir, file)?;
    if text.is_empty() {
        return Ok(None);
    }
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|_| AppError::Corrupt { file, line: 1 })
}

pub(crate) fn lines<T: DeserializeOwned>(
    text: &str,
    file: &'static str,
) -> Result<Vec<T>, AppError> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| serde_json::from_str(l).map_err(|_| AppError::Corrupt { file, line: i + 1 }))
        .collect()
}
