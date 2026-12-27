//! MVP-5b: an encrypted backup restores on a fresh phone, and nothing else opens it. Synthetic data only.
#![allow(clippy::unwrap_used)]

use std::{fs, path::PathBuf};

use regia_app::{App, AppError, BackupError};
use time::{Duration, OffsetDateTime};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("regia-backup-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn now() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_765_350_000).unwrap()
}

fn kind(e: AppError) -> BackupError {
    match e {
        AppError::Backup(b) => b,
        other => panic!("not a backup error: {other}"),
    }
}

/// A phone with two notes (one confirmed, so it is a reminder) and a backup file made with a confirmed code.
fn phone_with_backup(name: &str) -> (App, String, PathBuf, PathBuf) {
    let d = dir(name);
    let app = App::open(&d.join("store")).unwrap();
    let c = app
        .capture("Chiamare il dentista domani alle dieci", now())
        .unwrap();
    if let regia_app::Due::At { at, .. } = c.proposal {
        app.confirm(&c.note.id, at, now()).unwrap();
    }
    let id = app.capture("Comprare late e pane", now()).unwrap().note.id;
    app.edit(&id, "Comprare latte e pane", now()).unwrap();
    let code = app.backup_setup().unwrap();
    app.backup_confirm(&code).unwrap();
    let file = d.join("regia.backup");
    app.backup_to(&file).unwrap();
    app.backup_saved(now() + Duration::hours(1)).unwrap();
    (app, code, file, d)
}

#[test]
fn a_backup_restores_on_a_fresh_phone_and_the_same_code_keeps_working() {
    let (app, code, file, d) = phone_with_backup("roundtrip");
    let before = app.notes().unwrap();
    let audit = app.audit().unwrap();
    assert_eq!(before.len(), 2);
    let sealed = fs::read(&file).unwrap();
    // Encrypted: no note text in the file.
    assert!(!String::from_utf8_lossy(&sealed).contains("dentista"));

    let fresh = App::open(&d.join("new-phone")).unwrap();
    // Typed the way a person copies it: lower case, with spaces.
    let typed = code.to_lowercase().replace('-', "- ");
    let restored = fresh.restore(&sealed, &typed).unwrap();
    assert_eq!(restored.notes().unwrap(), before);
    assert_eq!(restored.audit().unwrap(), audit);
    let edited = before.iter().find(|n| n.text.contains("latte")).unwrap();
    assert_eq!(
        restored.original(&edited.id).unwrap().as_deref(),
        Some("Comprare late e pane")
    );
    assert_eq!(
        restored.reminders(now()).unwrap(),
        app.reminders(now()).unwrap()
    );
    // The restored phone makes backups the same code opens, without a new setup.
    let status = restored.backup_status().unwrap();
    assert!(status.set_up && status.confirmed && status.last.is_none());
    let again = d.join("again.backup");
    restored.backup_to(&again).unwrap();
    let third = App::open(&d.join("third")).unwrap();
    assert_eq!(
        third
            .restore(&fs::read(&again).unwrap(), &code)
            .unwrap()
            .notes()
            .unwrap(),
        before
    );
}

#[test]
fn a_backup_made_before_the_database_still_restores() {
    let (app, code, file, d) = phone_with_backup("format-1");
    let plain = regia_share::recovery::open(&fs::read(&file).unwrap(), &code).unwrap();
    let mut old: serde_json::Value = serde_json::from_slice(&plain).unwrap();
    old["format"] = "regia-backup-1".into();
    old.as_object_mut().unwrap().remove("originals");
    let recipient = old["recipient"].as_str().unwrap();
    let sealed = regia_share::recovery::seal(old.to_string().as_bytes(), recipient).unwrap();
    let fresh = App::open(&d.join("new-phone")).unwrap();
    let restored = fresh.restore(&sealed, &code).unwrap();
    assert_eq!(restored.notes().unwrap(), app.notes().unwrap());
    assert_eq!(restored.audit().unwrap(), app.audit().unwrap());
}

#[test]
fn no_backup_until_the_code_is_confirmed() {
    let d = dir("confirm");
    let app = App::open(&d.join("store")).unwrap();
    let file = d.join("x.backup");
    assert_eq!(
        kind(app.backup_to(&file).unwrap_err()),
        BackupError::NotSetUp
    );
    let code = app.backup_setup().unwrap();
    assert_eq!(
        kind(app.backup_to(&file).unwrap_err()),
        BackupError::NotConfirmed
    );
    // A code that is not this key's, a typo and a code of another key are all refused.
    let other = App::open(&d.join("other")).unwrap().backup_setup().unwrap();
    assert_eq!(
        kind(app.backup_confirm(&other).unwrap_err()),
        BackupError::WrongCode
    );
    assert_eq!(
        kind(app.backup_confirm("hello").unwrap_err()),
        BackupError::WrongCode
    );
    assert!(!file.exists());
    app.backup_confirm(&code).unwrap();
    app.backup_to(&file).unwrap();
    // Written is not yet "the last backup": that is when the person has put the file where they want it.
    assert_eq!(app.backup_status().unwrap().last, None);
    app.backup_saved(now()).unwrap();
    assert_eq!(app.backup_status().unwrap().last, Some(now()));
}

#[test]
fn a_new_code_replaces_the_old_one_only_when_confirmed() {
    let (app, old, old_file, d) = phone_with_backup("rotate");
    let new = app.backup_setup().unwrap();
    // Left half way: the old key still works and backups are still allowed.
    assert!(app.backup_status().unwrap().confirmed);
    let file = d.join("still-old.backup");
    app.backup_to(&file).unwrap();
    let probe = App::open(&d.join("probe-old")).unwrap();
    assert!(probe.restore(&fs::read(&file).unwrap(), &old).is_ok());
    // While the new key waits, the old code cannot pass for it.
    assert_eq!(
        kind(app.backup_confirm(&old).unwrap_err()),
        BackupError::WrongCode
    );
    app.backup_confirm(&new).unwrap();
    let after = d.join("new.backup");
    app.backup_to(&after).unwrap();
    // Now only the new code opens new backups, and the old file still needs the old code.
    let sealed = fs::read(&after).unwrap();
    let wrong = App::open(&d.join("probe-wrong")).unwrap();
    assert_eq!(
        kind(wrong.restore(&sealed, &old).unwrap_err()),
        BackupError::Unreadable
    );
    let right = App::open(&d.join("probe-new")).unwrap();
    assert_eq!(
        right.restore(&sealed, &new).unwrap().notes().unwrap().len(),
        2
    );
    let older = App::open(&d.join("probe-older")).unwrap();
    assert!(older.restore(&fs::read(&old_file).unwrap(), &old).is_ok());
}

#[test]
fn restore_refuses_a_phone_that_is_already_in_a_family() {
    let (_, code, file, d) = phone_with_backup("family");
    let fresh = App::open(&d.join("in-family")).unwrap();
    let raw = rusqlite::Connection::open(d.join("in-family/regia.db")).unwrap();
    raw.execute("INSERT INTO meta VALUES ('family', '{}')", [])
        .unwrap();
    let sealed = fs::read(&file).unwrap();
    assert_eq!(
        kind(fresh.restore(&sealed, &code).unwrap_err()),
        BackupError::NotEmpty
    );
    assert!(fresh.audit().unwrap().is_empty());
}

#[test]
fn a_wrong_code_or_a_damaged_file_restores_nothing_and_writes_nothing() {
    let (_, code, file, d) = phone_with_backup("refuse");
    let sealed = fs::read(&file).unwrap();
    let fresh = App::open(&d.join("fresh")).unwrap();
    let identity = || -> String {
        rusqlite::Connection::open(d.join("fresh/regia.db"))
            .unwrap()
            .query_row("SELECT value FROM meta WHERE key = 'identity'", [], |r| {
                r.get(0)
            })
            .unwrap()
    };
    let identity_before = identity();
    let other = App::open(&d.join("o")).unwrap().backup_setup().unwrap();
    assert_eq!(
        kind(fresh.restore(&sealed, &other).unwrap_err()),
        BackupError::Unreadable
    );
    assert_eq!(
        kind(fresh.restore(&sealed, "hello").unwrap_err()),
        BackupError::WrongCode
    );
    let mut damaged = sealed.clone();
    let mid = damaged.len() / 2;
    damaged[mid] ^= 1;
    assert_eq!(
        kind(fresh.restore(&damaged, &code).unwrap_err()),
        BackupError::Unreadable
    );
    assert_eq!(
        kind(fresh.restore(b"", &code).unwrap_err()),
        BackupError::Unreadable
    );
    assert_eq!(identity(), identity_before);
    assert!(fresh.notes().unwrap().is_empty());
}

#[test]
fn restore_never_overwrites_a_phone_that_has_notes() {
    let (app, code, file, _) = phone_with_backup("notempty");
    let sealed = fs::read(&file).unwrap();
    assert_eq!(
        kind(app.restore(&sealed, &code).unwrap_err()),
        BackupError::NotEmpty
    );
    assert_eq!(app.notes().unwrap().len(), 2);
}

#[test]
fn a_damaged_store_is_not_backed_up() {
    let (app, _, _, d) = phone_with_backup("corrupt");
    let raw = rusqlite::Connection::open(d.join("store/regia.db")).unwrap();
    raw.execute("UPDATE object SET json = 'not json' WHERE seq = 1", [])
        .unwrap();
    let file = d.join("bad.backup");
    assert!(matches!(
        app.backup_to(&file),
        Err(AppError::Corrupt { .. })
    ));
    assert!(!file.exists());
}
