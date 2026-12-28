//! The store: what a killed process leaves behind, and the move from the files of 0.10. Synthetic data only.
#![allow(clippy::unwrap_used)]

use std::{
    env, fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use regia_app::{App, AppError};
use rusqlite::Connection;
use time::{Duration, OffsetDateTime};

const FILES: [&str; 3] = ["identity.json", "objects.jsonl", "audit.jsonl"];

fn dir(name: &str) -> PathBuf {
    let d = env::temp_dir().join(format!("regia-store-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn now() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_765_350_000).unwrap()
}

/// The files written by 0.10.2 for a made-up person: notes, a correction, a list with purchases, a repetition.
fn old_phone(name: &str) -> PathBuf {
    let d = dir(name);
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/0.10.2");
    for f in FILES {
        fs::copy(from.join(f), d.join(f)).unwrap();
    }
    d
}

fn texts(notes: Vec<regia_app::Note>) -> Vec<String> {
    let mut t: Vec<String> = notes.into_iter().map(|n| n.text).collect();
    t.sort();
    t
}

fn check_moved(d: &Path) {
    let app = App::open(d).unwrap();
    assert_eq!(
        texts(app.notes().unwrap()),
        [
            "Chiamare il dentista domani alle dieci",
            "Pagare il bollo",
            "Portare fuori la carta ogni lunedì alle 9"
        ]
    );
    assert_eq!(texts(app.list().unwrap()), ["Pane"]);
    assert_eq!(app.done().unwrap().len(), 1);
    assert_eq!(app.reminders(now()).unwrap().len(), 2);
    assert_eq!(app.audit().unwrap().len(), 12);
    let later = now() + Duration::days(40);
    assert_eq!(app.suggestions(later).unwrap()[0].text, "Latte");
    // Nobody can say any more what the corrected note first said: nothing is made up.
    for n in app.notes().unwrap() {
        assert_eq!(app.original(&n.id).unwrap(), None);
    }
    for f in FILES {
        assert!(!d.join(f).exists());
        assert!(d.join("legacy").join(f).exists(), "kept for a while");
    }
    app.capture("Una nota nuova", now()).unwrap();
}

#[test]
fn the_files_of_the_previous_version_are_moved_in_whole() {
    let d = old_phone("move");
    check_moved(&d);
    // The second opening changes nothing.
    assert_eq!(App::open(&d).unwrap().notes().unwrap().len(), 4);
}

#[test]
fn an_interrupted_move_starts_again_or_is_finished() {
    // Killed while filling the new database.
    let d = old_phone("half");
    fs::write(d.join("regia.db.new"), "half").unwrap();
    fs::write(d.join("regia.db.new-wal"), "half").unwrap();
    check_moved(&d);

    // Killed after the database was in place, with some files not put away yet.
    let d = old_phone("late");
    App::open(&d).unwrap();
    fs::rename(d.join("legacy/audit.jsonl"), d.join("audit.jsonl")).unwrap();
    check_moved(&d);
}

#[test]
fn an_unreadable_line_stops_the_move_and_every_file_stays() {
    let d = old_phone("bad");
    let path = d.join("objects.jsonl");
    let mut text = fs::read_to_string(&path).unwrap();
    let line = text.lines().count() + 1;
    text.push_str("{not json\n");
    fs::write(&path, &text).unwrap();
    for _ in 0..2 {
        match App::open(&d) {
            Err(AppError::Corrupt { file, line: at }) => {
                assert_eq!((file, at), ("objects.jsonl", line));
            }
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
    assert!(!d.join("regia.db").exists());

    let d = old_phone("lost");
    fs::remove_file(d.join("identity.json")).unwrap();
    assert!(matches!(App::open(&d), Err(AppError::Storage(_))));
    assert!(d.join("objects.jsonl").exists() && !d.join("regia.db").exists());
}

#[test]
fn a_store_of_an_earlier_version_gets_what_it_lacks() {
    for (version, older) in [
        (
            1,
            "DROP TABLE words; DROP TABLE gone; PRAGMA user_version = 1;",
        ),
        (2, "DROP TABLE gone; PRAGMA user_version = 2;"),
    ] {
        let d = dir(&format!("version-{version}"));
        let app = App::open(&d).unwrap();
        let id = app
            .capture("Chiamare il veterinario", now())
            .unwrap()
            .note
            .id;
        drop(app);
        let raw = Connection::open(d.join("regia.db")).unwrap();
        raw.execute_batch(older).unwrap();
        drop(raw);
        let app = App::open(&d).unwrap();
        assert_eq!(app.ask("veterinario", now()).unwrap().found.len(), 1);
        app.cancel(&id, now()).unwrap();
        assert_eq!(app.empty_bin(now() + Duration::days(31)).unwrap(), 1);
    }
}

/// Run again by the test below as a process of its own: it writes until it is killed.
#[test]
fn child_that_writes_until_killed() {
    let Ok(d) = env::var("REGIA_KILLED_STORE") else {
        return;
    };
    let app = App::open(Path::new(&d)).unwrap();
    for i in 0..u32::MAX {
        let id = app.capture(&format!("Nota {i}"), now()).unwrap().note.id;
        app.complete(&id, now()).unwrap();
        println!("done {i}");
    }
}

#[test]
fn a_killed_process_loses_nothing_it_had_said_was_saved() {
    let d = dir("killed");
    for round in 0..5 {
        let mut child = Command::new(env::current_exe().unwrap())
            .args(["child_that_writes_until_killed", "--exact", "--nocapture"])
            .env("REGIA_KILLED_STORE", &d)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        let said = out
            .lines()
            .map_while(Result::ok)
            .filter(|l| l.starts_with("done "))
            .take(20 + round)
            .count();
        child.kill().unwrap();
        child.wait().unwrap();

        let app = App::open(&d).unwrap();
        let completed = app.audit().unwrap().len();
        assert!(completed >= said);
        let raw = Connection::open(d.join("regia.db")).unwrap();
        let ok: String = raw
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap();
        assert_eq!(ok, "ok");
        // A note is done exactly when its record says so.
        let done: i64 = raw
            .query_row(
                "SELECT count(*) FROM object WHERE status = 'done'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(usize::try_from(done).unwrap(), completed);
        drop((app, raw));
        fs::remove_dir_all(&d).unwrap();
    }
}
