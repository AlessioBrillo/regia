//! MVP-3 end to end: a real relay on a local port and three phones (admin, partner, child). Synthetic data only.
#![allow(clippy::unwrap_used)]

mod common;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use axum::response::IntoResponse;
use common::{KEY, dir, join, now, person, relay, serve, serve_app, status};
use regia_app::{App, AppError, Repeat, RepeatUnit, Timestamp, Who};
use regia_share::{Body, Change, DeviceKeys, Op, PROTOCOL, Relay};
use time::Duration;

fn texts(app: &App) -> Vec<String> {
    let mut t: Vec<String> = app.list().unwrap().into_iter().map(|n| n.text).collect();
    t.sort();
    t
}

fn add(app: &App, item: &str) {
    app.add_items(&[item.to_owned()], now()).unwrap();
}

fn id_of(app: &App, item: &str) -> String {
    app.list()
        .unwrap()
        .into_iter()
        .find(|n| n.text == item)
        .unwrap()
        .id
}

#[test]
fn a_family_shares_the_list_and_assigned_reminders_and_nothing_else() {
    let (url, db) = relay("share");
    let papa = App::open(&dir("papa")).unwrap();
    let mamma = App::open(&dir("mamma")).unwrap();

    // Existing items are published; a personal note never is.
    add(&papa, "latte-segreto");
    papa.capture("Diario privato zanzibar", now()).unwrap();
    papa.create_family(&url, KEY, "Papa-riservato").unwrap();
    add(&mamma, "biscotti-segreti");
    join(&papa, &mamma, "Mamma-riservata");
    papa.sync(now()).unwrap();
    assert_eq!(texts(&papa), ["biscotti-segreti", "latte-segreto"]);
    assert_eq!(texts(&mamma), ["biscotti-segreti", "latte-segreto"]);
    assert!(
        mamma.notes().unwrap().is_empty(),
        "personal note stays home"
    );

    // Papa writes, mamma is told.
    add(&papa, "pane");
    papa.sync(now()).unwrap();
    let report = mamma.sync(now()).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    assert_eq!(report.added[0].text, "pane");
    assert_eq!(report.added[0].by, "Papa-riservato");

    // Mamma buys it; it leaves both lists.
    mamma.bought(&id_of(&mamma, "pane"), now()).unwrap();
    mamma.sync(now()).unwrap();
    papa.sync(now()).unwrap();
    assert!(!texts(&papa).contains(&"pane".to_owned()));

    // A reminder assigned to mamma rings on her phone only.
    let note = papa
        .capture("Ritirare il pacco domani alle dieci", now())
        .unwrap();
    let due = now() + Duration::hours(20);
    papa.assign(&note.note.id, &person(&papa, "Mamma-riservata"), due, now())
        .unwrap();
    papa.sync(now()).unwrap();
    let report = mamma.sync(now()).unwrap();
    assert_eq!(report.assigned.len(), 1, "{report:?}");
    assert_eq!(mamma.reminders(now()).unwrap().len(), 1);
    assert!(papa.reminders(now()).unwrap().is_empty());
    assert_eq!(
        papa.notes().unwrap()[0].assigned_to.as_deref(),
        Some("Mamma-riservata")
    );

    // She does it; he sees it done.
    mamma.complete(&note.note.id, now()).unwrap();
    mamma.sync(now()).unwrap();
    papa.sync(now()).unwrap();
    assert!(papa.notes().unwrap().iter().all(|n| n.id != note.note.id));

    // The relay holds nothing readable.
    let mut stored = fs::read(&db).unwrap();
    stored.extend(fs::read(db.with_extension("db-wal")).unwrap_or_default());
    for secret in [
        "latte-segreto",
        "biscotti-segreti",
        "Ritirare il pacco",
        "zanzibar",
        "Papa-riservato",
        "Mamma-riservata",
    ] {
        assert!(
            !stored.windows(secret.len()).any(|w| w == secret.as_bytes()),
            "{secret} readable on the relay"
        );
    }
}

/// A note of `app` given to the member called `name`, sent to the relay.
fn give(app: &App, text: &str, name: &str) -> String {
    let id = app.capture(text, now()).unwrap().note.id;
    let due = now() + Duration::hours(20);
    app.assign(&id, &person(app, name), due, now()).unwrap();
    app.sync(now()).unwrap();
    id
}

#[test]
fn who_assigned_a_reminder_is_told_once_when_it_is_closed_and_nobody_else_is() {
    let (url, _) = relay("closed");
    let papa = App::open(&dir("cl-papa")).unwrap();
    let mamma = App::open(&dir("cl-mamma")).unwrap();
    let marco = App::open(&dir("cl-marco")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    join(&papa, &marco, "Marco");
    mamma.sync(now()).unwrap();

    let done = give(&papa, "Ritirare il pacco", "Marco");
    let deleted = give(&papa, "Comprare i francobolli", "Marco");
    let own = give(&papa, "Chiamare la scuola", "Marco");
    marco.sync(now()).unwrap();
    mamma.sync(now()).unwrap();
    // Putting it off does not make the reminder his own request.
    let later = now() + Duration::hours(21);
    marco.confirm(&done, later, now()).unwrap();
    marco.sync(now()).unwrap();
    assert!(papa.sync(now()).unwrap().closed.is_empty());

    marco.complete(&done, now()).unwrap();
    marco.cancel(&deleted, now()).unwrap();
    // What papa closes himself is no news to him, nor to marco's own phone.
    papa.complete(&own, now()).unwrap();
    assert!(marco.sync(now()).unwrap().closed.is_empty());
    let told: Vec<_> = papa
        .sync(now())
        .unwrap()
        .closed
        .into_iter()
        .map(|c| (c.text, c.by, c.done))
        .collect();
    assert_eq!(
        told,
        [
            ("Ritirare il pacco".to_owned(), "Marco".to_owned(), true),
            (
                "Comprare i francobolli".to_owned(),
                "Marco".to_owned(),
                false
            ),
        ]
    );
    assert!(papa.sync(now()).unwrap().closed.is_empty(), "told once");
    assert!(mamma.sync(now()).unwrap().closed.is_empty());
    assert!(marco.sync(now()).unwrap().closed.is_empty());
}

#[test]
fn a_reminder_taken_back_stops_ringing_on_the_other_phone() {
    let (url, _) = relay("back");
    let papa = App::open(&dir("back-papa")).unwrap();
    let mamma = App::open(&dir("back-mamma")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    let id = give(&papa, "Ritirare il pacco", "Mamma");
    mamma.sync(now()).unwrap();
    assert_eq!(mamma.reminders(now()).unwrap().len(), 1);

    let due = now() + Duration::hours(21);
    let mine = papa
        .assign(&id, &person(&papa, "Papa"), due, now())
        .unwrap();
    assert!(mine.mine);
    papa.sync(now()).unwrap();
    mamma.sync(now()).unwrap();
    assert_eq!(papa.reminders(now()).unwrap().len(), 1);
    assert!(mamma.reminders(now()).unwrap().is_empty());
}

#[test]
fn a_correction_and_an_undo_reach_the_others() {
    let (url, _) = relay("undo");
    let papa = App::open(&dir("un-papa")).unwrap();
    let marco = App::open(&dir("un-marco")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &marco, "Marco");
    let id = give(&papa, "Ritirare il paco", "Marco");
    marco.sync(now()).unwrap();

    papa.edit(&id, "Ritirare il pacco", now()).unwrap();
    papa.sync(now()).unwrap();
    assert!(marco.sync(now()).unwrap().assigned.is_empty(), "not new");
    assert_eq!(marco.reminders(now()).unwrap()[0].text, "Ritirare il pacco");

    marco.complete(&id, now()).unwrap();
    marco.sync(now()).unwrap();
    assert_eq!(papa.sync(now()).unwrap().closed.len(), 1);
    assert_eq!(papa.done().unwrap().len(), 1);
    marco.reopen(&id, None, now()).unwrap();
    marco.sync(now()).unwrap();
    papa.sync(now()).unwrap();
    assert_eq!(papa.notes().unwrap().len(), 1, "open again for both");
    assert!(papa.done().unwrap().is_empty());
}

#[test]
fn who_gave_a_repeating_reminder_is_told_every_time_it_is_done() {
    let (url, _) = relay("weekly");
    let papa = App::open(&dir("we-papa")).unwrap();
    let marco = App::open(&dir("we-marco")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &marco, "Marco");
    let id = give(&papa, "Portare fuori la carta", "Marco");
    let due = now() + Duration::hours(20);
    let weekly = Repeat {
        every: std::num::NonZeroU16::MIN,
        unit: RepeatUnit::Week,
        from: Timestamp(due),
    };
    papa.repeat(&id, Some(weekly), now()).unwrap();
    papa.sync(now()).unwrap();
    marco.sync(now()).unwrap();
    assert_eq!(marco.notes().unwrap()[0].repeat, Some(weekly));

    for week in 0..2 {
        let at = due + Duration::days(7 * week) + Duration::hours(1);
        let next = due + Duration::days(7 * (week + 1));
        marco.complete_until(&id, Some(next), at).unwrap();
        marco.sync(at).unwrap();
        let closed = papa.sync(at).unwrap().closed;
        assert_eq!(closed.len(), 1, "week {week}");
        assert!(closed[0].done);
        assert_eq!(papa.notes().unwrap()[0].due, Some(next));
    }
}

#[test]
fn a_removed_member_gets_nothing_new_and_keeps_the_unsent_changes() {
    let (url, _) = relay("remove");
    let papa = App::open(&dir("rm-papa")).unwrap();
    let mamma = App::open(&dir("rm-mamma")).unwrap();
    let figlio = App::open(&dir("rm-figlio")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    join(&papa, &figlio, "Figlio");
    add(&figlio, "caramelle");
    figlio.sync(now()).unwrap();

    add(&figlio, "offline-del-figlio");
    let device = status(&papa)
        .members
        .into_iter()
        .find(|m| m.name == "Figlio")
        .unwrap()
        .device;
    papa.remove_member(&device, now()).unwrap();
    add(&papa, "dopo-la-rimozione");
    papa.sync(now()).unwrap();

    let report = figlio.sync(now()).unwrap();
    assert!(report.removed, "{report:?}");
    assert!(!texts(&figlio).contains(&"dopo-la-rimozione".to_owned()));
    assert!(
        texts(&figlio).contains(&"caramelle".to_owned()),
        "copies stay"
    );
    assert!(status(&figlio).unsent > 0, "nothing is lost silently");
    mamma.sync(now()).unwrap();
    assert!(!texts(&mamma).contains(&"offline-del-figlio".to_owned()));
    assert_eq!(status(&mamma).members.len(), 2);
}

#[test]
fn a_new_phone_starts_from_the_snapshot_and_keeps_the_persons_reminders() {
    let (url, _) = relay("phone");
    let papa = App::open(&dir("ph-papa")).unwrap();
    let mamma = App::open(&dir("ph-mamma")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    add(&papa, "latte");
    let note = papa.capture("Chiamare il nonno", now()).unwrap();
    let due = now() + Duration::hours(20);
    let before = person(&papa, "Mamma");
    papa.assign(&note.note.id, &before, due, now()).unwrap();
    papa.sync(now()).unwrap();

    let new_phone = App::open(&dir("ph-mamma-2")).unwrap();
    join(&papa, &new_phone, "Mamma");
    assert_eq!(person(&papa, "Mamma"), before);
    assert_eq!(status(&papa).members.len(), 2);
    assert_eq!(texts(&new_phone), ["latte"]);
    assert_eq!(new_phone.reminders(now()).unwrap().len(), 1);
}

#[test]
fn a_concurrent_change_is_resolved_by_relay_order_and_shown() {
    let (url, _) = relay("conflict");
    let papa = App::open(&dir("cf-papa")).unwrap();
    let mamma = App::open(&dir("cf-mamma")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    add(&papa, "uova");
    papa.sync(now()).unwrap();
    mamma.sync(now()).unwrap();

    // Both act on the same item while apart: one buys it, the other discards it.
    let id = id_of(&papa, "uova");
    papa.bought(&id, now()).unwrap();
    mamma.cancel(&id, now()).unwrap();
    papa.sync(now()).unwrap();
    let report = mamma.sync(now()).unwrap();
    assert_eq!(report.conflicts, ["uova"], "{report:?}");
    let report = papa.sync(now()).unwrap();
    assert_eq!(report.conflicts, ["uova"], "{report:?}");
    assert!(texts(&papa).is_empty() && texts(&mamma).is_empty());
}

#[test]
fn habits_are_learnt_from_everyones_purchases() {
    let (url, _) = relay("habit");
    let papa = App::open(&dir("hb-papa")).unwrap();
    let mamma = App::open(&dir("hb-mamma")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    for week in 0..3 {
        let at = now() + Duration::weeks(week);
        let buyer = if week % 2 == 0 { &papa } else { &mamma };
        buyer.add_items(&["latte".to_owned()], at).unwrap();
        buyer.bought(&id_of(buyer, "latte"), at).unwrap();
        buyer.sync(at).unwrap();
        papa.sync(at).unwrap();
        mamma.sync(at).unwrap();
    }
    let later = now() + Duration::weeks(4);
    assert_eq!(mamma.suggestions(later).unwrap()[0].trips, 3);
    assert_eq!(papa.suggestions(later).unwrap()[0].key, "latte");
}

#[test]
fn without_a_family_the_app_works_as_before_and_bad_input_is_refused() {
    let app = App::open(&dir("alone")).unwrap();
    add(&app, "sale");
    assert!(app.family().unwrap().is_none());
    assert!(app.sync(now()).unwrap().added.is_empty());
    assert!(matches!(app.invite(), Err(AppError::Family(_))));
    assert!(matches!(app.join_family("ciao"), Err(AppError::Family(_))));
    assert!(matches!(
        app.create_family("http://example.org", KEY, "Papa"),
        Err(AppError::Family(_))
    ));
    assert!(app.family().unwrap().is_none());
}

/// What a member's phone stores about the family, to act as the relay or as a modified client would.
fn stored(dir: &std::path::Path) -> serde_json::Value {
    let text: String = rusqlite::Connection::open(dir.join("regia.db"))
        .unwrap()
        .query_row("SELECT value FROM meta WHERE key = 'family'", [], |r| {
            r.get(0)
        })
        .unwrap();
    serde_json::from_str(&text).unwrap()
}

/// The membership epoch a phone knows.
fn status_version(dir: &Path) -> u64 {
    stored(dir)["roster"]["version"].as_u64().unwrap()
}

fn raw_relay(state: &serde_json::Value) -> Relay {
    Relay::new(
        state["relay"].as_str().unwrap(),
        serde_json::from_value(state["circle"].clone()).unwrap(),
        state["token"].as_str().unwrap(),
    )
    .unwrap()
}

#[test]
fn a_lost_answer_to_a_removal_does_not_block_the_family() {
    let (url, _) = relay("lost");
    let papa_dir = dir("lo-papa");
    let papa = App::open(&papa_dir).unwrap();
    let mamma = App::open(&dir("lo-mamma")).unwrap();
    let figlio = App::open(&dir("lo-figlio")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    join(&papa, &figlio, "Figlio");
    let device = status(&papa)
        .members
        .into_iter()
        .find(|m| m.name == "Figlio")
        .unwrap()
        .device;
    // The relay did it, the admin's phone never learnt it.
    raw_relay(&stored(&papa_dir))
        .remove(device.parse().unwrap(), status_version(&papa_dir))
        .unwrap();

    papa.sync(now()).unwrap();
    assert_eq!(status(&papa).members.len(), 2);
    add(&papa, "riso");
    papa.sync(now()).unwrap();
    mamma.sync(now()).unwrap();
    assert_eq!(texts(&mamma), ["riso"]);
}

/// A relay that does what it is asked but, while the flag is up, loses its answers to what is sent to it.
fn deaf_relay(name: &str) -> (String, Arc<AtomicBool>) {
    let deaf = Arc::new(AtomicBool::new(false));
    let flag = deaf.clone();
    let lose = move |req: axum::extract::Request, next: axum::middleware::Next| {
        let flag = flag.clone();
        async move {
            let push = req.method() == "POST" && req.uri().path().ends_with("/ops");
            let answer = next.run(req).await;
            if push && flag.load(Ordering::SeqCst) {
                return axum::http::StatusCode::BAD_GATEWAY.into_response();
            }
            answer
        }
    };
    let app = regia_relay::app(&dir(name).join("relay.db"), KEY)
        .unwrap()
        .layer(axum::middleware::from_fn(lose));
    (serve_app(app), deaf)
}

#[test]
fn a_change_whose_answer_was_lost_is_not_sent_twice_over_a_newer_one() {
    let (url, deaf) = deaf_relay("deaf");
    let papa = App::open(&dir("deaf-papa")).unwrap();
    let mamma = App::open(&dir("deaf-mamma")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");

    // The relay has the item, papa's phone thinks it has not, and then he loses the network again.
    add(&papa, "latte");
    deaf.store(true, Ordering::SeqCst);
    assert!(papa.sync(now()).is_err());
    assert_eq!(status(&papa).unsent, 1);
    add(&papa, "pane");
    deaf.store(false, Ordering::SeqCst);

    // Mamma buys it meanwhile.
    mamma.sync(now()).unwrap();
    mamma.bought(&id_of(&mamma, "latte"), now()).unwrap();
    mamma.sync(now()).unwrap();

    papa.sync(now()).unwrap();
    assert_eq!(status(&papa).unsent, 0);
    let report = mamma.sync(now()).unwrap();
    assert!(report.conflicts.is_empty(), "{report:?}");
    assert_eq!(texts(&mamma), ["pane"], "the milk stays bought");
    assert_eq!(texts(&papa), ["pane"]);
}

#[test]
fn a_change_from_a_newer_app_waits_for_the_update_instead_of_being_lost() {
    let (url, _) = relay("newer");
    let papa_dir = dir("newer-papa");
    let papa = App::open(&papa_dir).unwrap();
    let mamma_dir = dir("newer-mamma");
    let mamma = App::open(&mamma_dir).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    papa.sync(now()).unwrap();
    let send = |version: u32| {
        let state = stored(&mamma_dir);
        let roster: regia_share::Roster = serde_json::from_value(state["roster"].clone()).unwrap();
        let op = Op {
            version,
            id: uuid::Uuid::now_v7(),
            circle: serde_json::from_value(state["circle"].clone()).unwrap(),
            author: serde_json::from_value(state["device"].clone()).unwrap(),
            body: Body::Changes { changes: vec![] },
        };
        let keys = DeviceKeys::from_secret(state["keys"].as_str().unwrap()).unwrap();
        let sealed = regia_share::seal(&keys, &op, &roster.members).unwrap();
        raw_relay(&state).push(roster.version, &sealed).unwrap()
    };

    add(&mamma, "latte");
    mamma.sync(now()).unwrap();
    let newer = send(PROTOCOL + 1);
    add(&papa, "pane");

    for _ in 0..2 {
        let report = papa.sync(now()).unwrap();
        assert!(report.outdated, "{report:?}");
        assert_eq!(texts(&papa), ["latte", "pane"], "what came before is kept");
        assert_eq!(status(&papa).unsent, 1, "and nothing is sent blindly");
        assert!(stored(&papa_dir)["cursor"].as_u64().unwrap() < newer);
    }
}

/// Writes the store in `dir` back as the files of 0.10, and removes the database.
fn as_old_files(dir: &Path) {
    let db = dir.join("regia.db");
    let raw = rusqlite::Connection::open(&db).unwrap();
    let column = |query: &str| -> Vec<String> {
        let mut s = raw.prepare(query).unwrap();
        let rows = s.query_map([], |r| r.get(0)).unwrap();
        rows.map(Result::unwrap).collect()
    };
    let lines = |query: &str| {
        let all = column(query);
        all.iter().fold(String::new(), |t, l| t + l + "\n")
    };
    let mut family = stored(dir);
    let revs: serde_json::Map<String, serde_json::Value> =
        column("SELECT json_object('id', object, 'seq', seq, 'author', author) FROM rev")
            .iter()
            .map(|r| {
                let r: serde_json::Value = serde_json::from_str(r).unwrap();
                let rev = serde_json::json!({ "seq": r["seq"], "author": r["author"] });
                (r["id"].as_str().unwrap().to_owned(), rev)
            })
            .collect();
    assert!(!revs.is_empty());
    family["revs"] = revs.into();
    family["seen"] = column("SELECT op FROM seen").into();
    family.as_object_mut().unwrap().remove("sending");
    fs::write(dir.join("family.json"), family.to_string()).unwrap();
    let identity = lines("SELECT value FROM meta WHERE key = 'identity'");
    fs::write(dir.join("identity.json"), identity).unwrap();
    let objects = lines("SELECT json FROM object ORDER BY seq");
    fs::write(dir.join("objects.jsonl"), objects).unwrap();
    let audit = lines("SELECT json FROM audit ORDER BY seq");
    fs::write(dir.join("audit.jsonl"), audit).unwrap();
    drop(raw);
    fs::remove_file(db).unwrap();
}

#[test]
fn a_family_goes_on_after_a_phone_moves_from_the_old_files() {
    let (url, _) = relay("old");
    let papa_dir = dir("old-papa");
    let papa = App::open(&papa_dir).unwrap();
    let mamma = App::open(&dir("old-mamma")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    add(&papa, "latte");
    papa.sync(now()).unwrap();
    mamma.sync(now()).unwrap();
    // Not sent yet when the app is updated.
    add(&papa, "pane");
    drop(papa);
    as_old_files(&papa_dir);

    let papa = App::open(&papa_dir).unwrap();
    assert_eq!(status(&papa).unsent, 1);
    mamma.bought(&id_of(&mamma, "latte"), now()).unwrap();
    mamma.sync(now()).unwrap();
    let report = papa.sync(now()).unwrap();
    assert!(report.conflicts.is_empty() && report.added.is_empty());
    mamma.sync(now()).unwrap();
    assert_eq!(texts(&papa), ["pane"]);
    assert_eq!(texts(&mamma), ["pane"]);
}

#[test]
fn an_appointment_is_seen_by_whom_it_concerns_and_a_private_one_by_nobody() {
    let (url, db) = relay("plan");
    let papa = App::open(&dir("plan-papa")).unwrap();
    let mamma = App::open(&dir("plan-mamma")).unwrap();
    let figlio = App::open(&dir("plan-figlio")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    join(&papa, &figlio, "Figlio");
    let sync = || {
        papa.sync(now()).unwrap();
        (mamma.sync(now()).unwrap(), figlio.sync(now()).unwrap())
    };
    sync();
    let starts = now() + Duration::hours(20);
    let ends = Some(starts + Duration::hours(2));
    let plan = |text: &str, who: &Who| {
        let id = papa.capture(text, now()).unwrap().note.id;
        papa.plan(&id, starts, ends, who, &[60], now()).unwrap()
    };

    let secret = plan("Visita zanzibar", &Who::Me);
    let dinner = plan("Cena dai nonni", &Who::Everyone);
    let mammas = Who::Member(person(&papa, "Mamma"));
    let dentist = plan("Dentista", &mammas);
    assert!(secret.mine && dinner.mine && !dentist.mine);
    let (m, f) = sync();
    assert_eq!((m.planned.len(), f.planned.len()), (2, 2), "{f:?}");
    assert_eq!(m.planned[0].by, "Papa");
    assert!(!m.planned[0].moved && m.assigned.is_empty());
    let seen = |app: &App| {
        let mut t: Vec<_> = app.notes().unwrap().into_iter().map(|n| n.text).collect();
        t.sort();
        t
    };
    assert_eq!(seen(&mamma), ["Cena dai nonni", "Dentista"]);
    assert_eq!(seen(&figlio), ["Cena dai nonni", "Dentista"]);
    // Everyone is reminded of the dinner, only mamma of the dentist.
    assert_eq!(mamma.reminders(now()).unwrap().len(), 2);
    let figlios = figlio.reminders(now()).unwrap();
    assert_eq!(figlios.len(), 1);
    assert_eq!(figlios[0].notices, [60]);
    let planned = figlios[0].appointment.unwrap();
    assert_eq!((planned.ends, planned.family), (ends, true));
    let mut stored = fs::read(&db).unwrap();
    stored.extend(fs::read(db.with_extension("db-wal")).unwrap_or_default());
    assert!(!stored.windows(8).any(|w| w == b"zanzibar"));

    // Moved: it keeps its length, and the others are told.
    let later = starts + Duration::hours(1);
    let moved = papa.confirm(&dinner.id, later, now()).unwrap();
    assert_eq!(
        moved.appointment.unwrap().ends,
        Some(later + Duration::hours(2))
    );
    let (m, _) = sync();
    assert!(m.planned.len() == 1 && m.planned[0].moved, "{m:?}");

    // Made private, it leaves the other phones and stays here as another note.
    let mine = papa
        .plan(&dinner.id, later, None, &Who::Me, &[], now())
        .unwrap();
    assert_ne!(mine.id, dinner.id);
    let (m, _) = sync();
    assert_eq!(m.closed.len(), 1, "{m:?}");
    assert_eq!(seen(&mamma), ["Dentista"]);
    papa.sync(now()).unwrap();
    assert_eq!(
        seen(&papa),
        ["Cena dai nonni", "Dentista", "Visita zanzibar"]
    );
}

fn device(app: &App, name: &str) -> String {
    let members = status(app).members;
    members.into_iter().find(|m| m.name == name).unwrap().device
}

/// Papa manages, Mamma is made the second manager, Figlio only belongs.
fn two_managers(name: &str) -> (String, [App; 3], [PathBuf; 3]) {
    let (url, _) = relay(name);
    let dirs = ["papa", "mamma", "figlio"].map(|who| dir(&format!("{name}-{who}")));
    let [papa, mamma, figlio] = [0, 1, 2].map(|i| App::open(&dirs[i]).unwrap());
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    join(&papa, &figlio, "Figlio");
    assert!(!status(&mamma).admin);
    papa.manage_member(&device(&papa, "Mamma"), true, now())
        .unwrap();
    for app in [&mamma, &figlio] {
        app.sync(now()).unwrap();
        let admins = status(app).members.into_iter().filter(|m| m.admin);
        assert_eq!(admins.count(), 2);
    }
    assert!(status(&mamma).admin && !status(&figlio).admin);
    (url, [papa, mamma, figlio], dirs)
}

#[test]
fn the_second_manager_replaces_the_phone_of_the_first() {
    let (_, [papa, mamma, figlio], _) = two_managers("second");
    add(&papa, "latte");
    papa.sync(now()).unwrap();
    // Papa's phone is lost. Mamma approves the new one under the same name: the old one is out.
    let new_phone = App::open(&dir("second-new")).unwrap();
    join(&mamma, &new_phone, "Papa");
    figlio.sync(now()).unwrap();
    assert_eq!(texts(&new_phone), ["latte"]);
    assert_eq!(status(&figlio).members.len(), 3);
    assert!(papa.sync(now()).unwrap().removed);
    // It belongs, and manages again only when she says so.
    assert!(!status(&new_phone).admin);
    mamma
        .manage_member(&device(&mamma, "Papa"), true, now())
        .unwrap();
    new_phone.sync(now()).unwrap();
    assert!(status(&new_phone).admin);
    new_phone
        .remove_member(&device(&new_phone, "Figlio"), now())
        .unwrap();
    assert!(figlio.sync(now()).unwrap().removed);
}

#[test]
fn two_managers_at_once_undo_nothing_of_each_other() {
    let (url, [papa, mamma, figlio], [papa_dir, ..]) = two_managers("both");
    // Papa removes Figlio on the relay, and his phone goes silent before publishing the new member list.
    let state = stored(&papa_dir);
    let gone = device(&papa, "Figlio");
    raw_relay(&state)
        .remove(gone.parse().unwrap(), status_version(&papa_dir))
        .unwrap();
    // Mamma does not take his change for a mistake of hers, and decides nothing on an old list.
    add(&mamma, "pane");
    mamma.sync(now()).unwrap();
    assert_eq!(status(&mamma).members.len(), 3);
    assert!(mamma.remove_member(&gone, now()).is_err());
    assert_eq!(status(&mamma).unsent, 1, "waiting, not lost");
    // An hour later he has not come back: her phone puts the list in order.
    let later = now() + Duration::hours(2);
    mamma.sync(later).unwrap();
    mamma.sync(later).unwrap();
    assert_eq!(status(&mamma).members.len(), 2);
    assert_eq!(status(&mamma).unsent, 0);
    // He does come back, and reads hers.
    papa.sync(later).unwrap();
    assert_eq!(status(&papa).members.len(), 2);
    assert_eq!(texts(&papa), ["pane"]);
    assert!(figlio.sync(later).unwrap().removed);

    // At most two, and nobody drops themselves.
    let zio = App::open(&dir("both-zio")).unwrap();
    join(&papa, &zio, "Zio");
    let zios = device(&papa, "Zio");
    assert!(papa.manage_member(&zios, true, later).is_err());
    let own = device(&papa, "Papa");
    assert!(papa.manage_member(&own, false, later).is_err());
    assert!(
        raw_relay(&stored(&papa_dir))
            .remove(own.parse().unwrap(), 99)
            .is_err()
    );
    assert!(!url.is_empty());
}

#[test]
fn a_member_list_by_who_does_not_manage_the_family_is_refused() {
    let (_, [papa, mamma, _], [_, mamma_dir, figlio_dir]) = two_managers("false-list");
    let forge = |dir: &Path| {
        let state = stored(dir);
        let mut roster: regia_share::Roster =
            serde_json::from_value(state["roster"].clone()).unwrap();
        let sealed_to = roster.members.clone();
        let epoch = roster.version;
        roster.version += 100;
        roster.members.retain(|m| m.name != "Papa");
        let op = Op {
            version: PROTOCOL,
            id: uuid::Uuid::now_v7(),
            circle: serde_json::from_value(state["circle"].clone()).unwrap(),
            author: serde_json::from_value(state["device"].clone()).unwrap(),
            body: Body::Roster(roster),
        };
        let keys = DeviceKeys::from_secret(state["keys"].as_str().unwrap()).unwrap();
        let sealed = regia_share::seal(&keys, &op, &sealed_to).unwrap();
        raw_relay(&state).push(epoch, &sealed)
    };
    // Figlio signs a list where he is not a manager.
    forge(&figlio_dir).unwrap();
    papa.sync(now()).unwrap();
    assert_eq!(status(&papa).members.len(), 3);
    // Mamma was one: no longer, and her list is not believed either.
    papa.manage_member(&device(&papa, "Mamma"), false, now())
        .unwrap();
    mamma.sync(now()).unwrap();
    assert!(!status(&mamma).admin);
    forge(&mamma_dir).unwrap();
    papa.sync(now()).unwrap();
    assert_eq!(status(&papa).members.len(), 3);
    assert!(mamma.invite().is_err());
}

fn operations(db: &Path) -> i64 {
    rusqlite::Connection::open(db)
        .unwrap()
        .query_row("SELECT count(*) FROM op", [], |r| r.get(0))
        .unwrap()
}

#[test]
fn the_relay_forgets_what_everyone_has_read_and_who_was_away_loses_nothing() {
    let (url, db) = relay("prune");
    let papa = App::open(&dir("prune-papa")).unwrap();
    let mamma = App::open(&dir("prune-mamma")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    for i in 0..10 {
        add(&papa, &format!("cosa {i}"));
        papa.sync(now()).unwrap();
    }
    mamma.sync(now()).unwrap();
    // Mamma is away while papa buys one, deletes another for good and publishes the state a month later.
    papa.bought(&id_of(&papa, "cosa 0"), now()).unwrap();
    let note = give(&papa, "Ritirare il pacco", "Mamma");
    papa.cancel(&note, now()).unwrap();
    let month = now() + Duration::days(31);
    assert_eq!(papa.empty_bin(month).unwrap(), 1);
    papa.sync(month).unwrap();
    let before = operations(&db);
    assert!(before > 10, "kept for her: {before}");
    mamma.sync(month).unwrap();
    papa.sync(month).unwrap();
    assert!(operations(&db) < 6, "{} left", operations(&db));
    assert_eq!(texts(&mamma).len(), 9);

    // Two months without her: the operations go, and the snapshot brings her up to date.
    add(&papa, "tardi");
    papa.bought(&id_of(&papa, "cosa 1"), month).unwrap();
    papa.sync(month).unwrap();
    papa.sync(month + Duration::days(31)).unwrap();
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute("UPDATE circle SET keep_day = keep_day - 61", [])
        .unwrap();
    papa.sync(month + Duration::days(31)).unwrap();
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute(
            "DELETE FROM op WHERE seq < (SELECT keep_from FROM circle)",
            [],
        )
        .unwrap();
    let report = mamma.sync(month + Duration::days(31)).unwrap();
    assert!(report.conflicts.is_empty(), "{report:?}");
    assert_eq!(texts(&mamma), texts(&papa));
}

#[test]
fn a_note_in_the_bin_for_a_month_is_gone_from_every_phone_for_good() {
    let (url, _) = relay("bin");
    let papa_dir = dir("bin-papa");
    let mamma_dir = dir("bin-mamma");
    let papa = App::open(&papa_dir).unwrap();
    let mamma = App::open(&mamma_dir).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    let id = give(&papa, "Ritirare zanzibar", "Mamma");
    let own = papa.capture("Diario quetzal", now()).unwrap().note.id;
    mamma.sync(now()).unwrap();
    papa.cancel(&id, now()).unwrap();
    papa.cancel(&own, now()).unwrap();
    papa.sync(now()).unwrap();
    mamma.sync(now()).unwrap();

    // For a month it can come back.
    let soon = now() + Duration::days(29);
    assert_eq!(papa.bin(soon).unwrap().len(), 2);
    assert_eq!(papa.empty_bin(soon).unwrap(), 0);
    papa.reopen(&own, None, soon).unwrap();
    papa.cancel(&own, now()).unwrap();

    let late = now() + Duration::days(31);
    assert_eq!(papa.empty_bin(late).unwrap(), 2);
    assert_eq!(mamma.empty_bin(late).unwrap(), 1);
    assert!(papa.bin(late).unwrap().is_empty());
    assert!(papa.reopen(&own, None, late).is_err());
    assert!(papa.ask("quetzal", late).unwrap().found.is_empty());
    assert!(
        !papa.audit().unwrap().is_empty(),
        "the audit has no content"
    );
    // The words are not in the files either, unless in what is still to be sent, sealed.
    for d in [&papa_dir, &mamma_dir] {
        for file in ["regia.db", "regia.db-wal"] {
            let bytes = fs::read(d.join(file)).unwrap_or_default();
            for word in ["zanzibar", "quetzal"] {
                let found = bytes.windows(word.len()).any(|w| w == word.as_bytes());
                assert!(!found, "{word} still in {file}");
            }
        }
    }
    // A late change to it, by a phone that had not heard, does not bring it back.
    papa.sync(late).unwrap();
    mamma.sync(late).unwrap();
    assert!(mamma.notes().unwrap().is_empty());
}

#[test]
fn a_snapshot_does_not_invent_conflicts() {
    let (url, _) = relay("nofalse");
    let papa = App::open(&dir("nf-papa")).unwrap();
    let figlio = App::open(&dir("nf-figlio")).unwrap();
    let mamma = App::open(&dir("nf-mamma")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &figlio, "Figlio");
    add(&papa, "olio");
    papa.sync(now()).unwrap();
    figlio.sync(now()).unwrap();
    join(&papa, &mamma, "Mamma");
    figlio.sync(now()).unwrap();
    figlio.bought(&id_of(&figlio, "olio"), now()).unwrap();
    figlio.sync(now()).unwrap();
    let report = mamma.sync(now()).unwrap();
    assert!(report.conflicts.is_empty(), "{report:?}");
    assert!(texts(&mamma).is_empty());
}

#[test]
fn a_member_cannot_overwrite_what_was_never_shared_nor_sign_for_others() {
    let (url, _) = relay("forge");
    let papa = App::open(&dir("forge-papa")).unwrap();
    let mamma_dir = dir("forge-mamma");
    let mamma = App::open(&mamma_dir).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    let private = papa.capture("Regalo a sorpresa", now()).unwrap().note;

    // A modified client that somehow learnt the id of a personal note sends a "change" to it.
    add(&mamma, "esca");
    let state = stored(&mamma_dir);
    let mut change: Change = serde_json::from_value(state["outbox"][0].clone()).unwrap();
    let mut task = serde_json::to_value(&change.task).unwrap();
    task["object"]["header"]["id"] = serde_json::json!(private.id);
    task["object"]["title"]["value"] = serde_json::json!("sovrascritto");
    change.task = serde_json::from_value(task).unwrap();
    let roster: regia_share::Roster = serde_json::from_value(state["roster"].clone()).unwrap();
    let op = Op {
        version: PROTOCOL,
        id: uuid::Uuid::now_v7(),
        circle: serde_json::from_value(state["circle"].clone()).unwrap(),
        author: serde_json::from_value(state["device"].clone()).unwrap(),
        body: Body::Changes {
            changes: vec![change],
        },
    };
    let keys = DeviceKeys::from_secret(state["keys"].as_str().unwrap()).unwrap();
    let sealed = regia_share::seal(&keys, &op, &roster.members).unwrap();
    raw_relay(&state).push(roster.version, &sealed).unwrap();

    papa.sync(now()).unwrap();
    assert_eq!(papa.notes().unwrap()[0].text, "Regalo a sorpresa");
}

#[test]
fn a_member_who_leaves_and_joins_again_does_not_bring_back_what_was_bought() {
    let (url, _) = relay("rejoin");
    let papa = App::open(&dir("rj-papa")).unwrap();
    let mamma = App::open(&dir("rj-mamma")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    add(&papa, "caffe");
    add(&papa, "sapone");
    papa.sync(now()).unwrap();
    mamma.sync(now()).unwrap();

    // Removed; while away one item is bought and one discarded.
    let device = status(&papa)
        .members
        .into_iter()
        .find(|m| !m.me)
        .unwrap()
        .device;
    papa.remove_member(&device, now()).unwrap();
    papa.bought(&id_of(&papa, "caffe"), now()).unwrap();
    papa.cancel(&id_of(&papa, "sapone"), now()).unwrap();
    papa.sync(now()).unwrap();

    mamma.leave_family().unwrap();
    join(&papa, &mamma, "Mamma");
    papa.sync(now()).unwrap();
    mamma.sync(now()).unwrap();
    assert!(texts(&papa).is_empty(), "{:?}", texts(&papa));
    assert!(texts(&mamma).is_empty(), "{:?}", texts(&mamma));
}

#[test]
fn a_flood_stops_only_who_makes_it() {
    let (url, _) = relay("flood");
    let papa = App::open(&dir("fl-papa")).unwrap();
    let mamma_dir = dir("fl-mamma");
    let mamma = App::open(&mamma_dir).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    let state = stored(&mamma_dir);
    let refused = |relay: &Relay| {
        (0..400).any(|_| {
            matches!(relay.pull(0), Err(regia_share::ShareError::Network(s)) if s.contains("429"))
        })
    };
    assert!(refused(&raw_relay(&state).with_token("a-stranger")));
    papa.sync(now()).unwrap();
    assert!(refused(&raw_relay(&state)), "a device has a limit too");
    papa.sync(now()).unwrap();
}

#[test]
fn the_admin_deletes_the_family_and_the_phones_keep_what_they_have() {
    let (url, db) = relay("delete");
    let papa = App::open(&dir("de-papa")).unwrap();
    let mamma = App::open(&dir("de-mamma")).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    add(&papa, "riso");
    papa.sync(now()).unwrap();
    mamma.sync(now()).unwrap();

    assert!(mamma.delete_family().is_err(), "only who manages it");
    assert!(!mamma.sync(now()).unwrap().removed);
    papa.delete_family().unwrap();
    assert!(papa.family().unwrap().is_none());
    assert!(mamma.sync(now()).unwrap().removed);
    assert_eq!(texts(&papa), ["riso"]);
    assert_eq!(texts(&mamma), ["riso"]);
    // The same relay takes a new family.
    papa.create_family(&url, KEY, "Papa").unwrap();
    assert!(db.exists());
}

#[test]
fn a_restored_relay_loses_no_change_and_readmits_nobody() {
    let (url, db) = relay("restore");
    let papa_dir = dir("re-papa");
    let mamma_dir = dir("re-mamma");
    let figlio_dir = dir("re-figlio");
    let papa = App::open(&papa_dir).unwrap();
    let mamma = App::open(&mamma_dir).unwrap();
    let figlio = App::open(&figlio_dir).unwrap();
    papa.create_family(&url, KEY, "Papa").unwrap();
    join(&papa, &mamma, "Mamma");
    join(&papa, &figlio, "Figlio");
    // The first request of the day made a copy, before any of this: take one as it is now.
    let copy = db.with_extension("copy");
    fs::copy(&db, &copy).unwrap();
    fs::copy(db.with_extension("db-wal"), copy.with_extension("copy-wal")).unwrap();

    // After the copy: a change mamma has not seen, and a removal.
    let device = status(&papa)
        .members
        .into_iter()
        .find(|m| m.name == "Figlio")
        .unwrap()
        .device;
    papa.remove_member(&device, now()).unwrap();
    add(&papa, "riso");
    papa.sync(now()).unwrap();

    let restored = db.with_file_name("restored.db");
    regia_relay::restore(&copy, &restored).unwrap();
    let new_url = serve(&restored);
    for d in [&papa_dir, &mamma_dir, &figlio_dir] {
        rusqlite::Connection::open(d.join("regia.db"))
            .unwrap()
            .execute(
                "UPDATE meta SET value = replace(value, ?1, ?2) WHERE key = 'family'",
                [&url, &new_url],
            )
            .unwrap();
    }
    add(&mamma, "pane");
    // The admin's phone first removes Figlio again, then publishes the state; then mamma can send.
    for _ in 0..3 {
        papa.sync(now()).unwrap();
        mamma.sync(now()).unwrap();
    }
    papa.sync(now()).unwrap();
    assert_eq!(texts(&mamma), ["pane", "riso"]);
    assert_eq!(texts(&papa), ["pane", "riso"]);
    assert!(figlio.sync(now()).unwrap().removed);
}
