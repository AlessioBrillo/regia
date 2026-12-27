//! ASK-01: the frozen questions (`ask-v1`) over one made-up store, with a real relay for the other members. Rules and
//! thresholds in `docs/experiments/ask-01`. Synthetic data only.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::{KEY, dir, join, person, relay};
use regia_app::{App, Repeat, RepeatUnit, Timestamp, Who, Whose};
use serde::Deserialize;
use time::{Date, Duration, Month, OffsetDateTime, UtcOffset};

#[derive(Deserialize)]
struct Case {
    q: String,
    want: BTreeSet<String>,
}

fn at(month: Month, day: u8, hour: u8, minute: u8) -> OffsetDateTime {
    Date::from_calendar_date(2026, month, day)
        .unwrap()
        .with_hms(hour, minute, 0)
        .unwrap()
        .assume_offset(UtcOffset::from_hms(1, 0, 0).unwrap())
}

fn nov(day: u8, hour: u8, minute: u8) -> OffsetDateTime {
    at(Month::November, day, hour, minute)
}

/// The store the questions are about, and the name each note has in the set.
fn store() -> (App, BTreeMap<String, &'static str>) {
    let (url, _) = relay("ask");
    let app = App::open(&dir("ask-io")).unwrap();
    app.create_family(&url, KEY, "Papa").unwrap();
    for name in ["Mamma", "Luca"] {
        let other = App::open(&dir(&format!("ask-{name}"))).unwrap();
        join(&app, &other, name);
    }
    let long_ago = nov(1, 8, 0);
    let mut names = BTreeMap::new();
    let mut note = |key: &'static str, text: &str| {
        let id = app.capture(text, long_ago).unwrap().note.id;
        names.insert(id.clone(), key);
        id
    };
    let member = |name: &str| Who::Member(person(&app, name));
    let plan = |id: &str, starts, who: &Who| {
        app.plan(id, starts, None, who, &[60], long_ago).unwrap();
    };
    plan(&note("dentista", "Dentista"), nov(19, 10, 0), &Who::Me);
    plan(
        &note("nonni", "Cena dai nonni"),
        nov(21, 20, 0),
        &Who::Everyone,
    );
    plan(
        &note("pediatra", "Pediatra per Sofia"),
        nov(17, 16, 30),
        &member("Mamma"),
    );
    plan(
        &note("maestra", "Colloquio con la maestra"),
        nov(16, 17, 0),
        &Who::Me,
    );
    plan(&note("marco", "Pranzo con Marco"), nov(22, 13, 0), &Who::Me);
    let birthday = at(Month::December, 20, 9, 0);
    plan(
        &note("compleanno", "Compleanno di Anna"),
        birthday,
        &Who::Me,
    );
    let swim = note("piscina", "Piscina");
    plan(&swim, nov(9, 18, 0), &Who::Me);
    let weekly = Repeat {
        every: 1.try_into().unwrap(),
        unit: RepeatUnit::Week,
        from: Timestamp(nov(9, 18, 0)),
    };
    app.repeat(&swim, Some(weekly), long_ago).unwrap();
    note("regalo", "Idea regalo per Anna: sciarpa rossa");
    let bill = note("bollo", "Pagare il bollo");
    app.confirm(&bill, nov(20, 9, 0), long_ago).unwrap();
    let book = note("libro", "Restituire il libro");
    app.confirm(&book, nov(13, 9, 0), long_ago).unwrap();
    let paper = note("carta", "Portare fuori la carta");
    app.assign(&paper, &person(&app, "Luca"), nov(18, 18, 0), long_ago)
        .unwrap();
    let plumber = note("idraulico", "Chiamare l'idraulico");
    app.complete(&plumber, nov(10, 11, 0)).unwrap();
    let card = note("tessera", "Rinnovare la tessera della biblioteca");
    app.complete(&card, nov(14, 11, 0)).unwrap();
    for (key, text) in [
        ("latte", "Latte"),
        ("pane", "Pane"),
        ("detersivo", "Detersivo"),
    ] {
        let items = app.add_items(&[text.to_owned()], long_ago).unwrap();
        names.insert(items[0].id.clone(), key);
    }
    let soap = names.iter().find(|(_, k)| **k == "detersivo").unwrap().0;
    app.bought(soap, nov(12, 18, 0)).unwrap();
    (app, names)
}

#[test]
fn the_questions_are_answered_with_the_right_notes() {
    let (app, names) = store();
    let now = nov(16, 9, 0);
    let set = include_str!("fixtures/ask-v1.jsonl");
    let (mut passed, mut wrong, mut missed) = (0, 0, vec![]);
    for line in set.lines() {
        let case: Case = serde_json::from_str(line).unwrap();
        let answer = app.ask(&case.q, now).unwrap();
        let got: BTreeSet<String> = answer
            .found
            .iter()
            .map(|f| names[&f.note.id].to_owned())
            .collect();
        if got == case.want {
            passed += 1;
            continue;
        }
        let asked = answer.question.range.is_some() || answer.question.whose != Whose::Anyone;
        wrong += usize::from(!answer.loose && asked && !got.is_subset(&case.want));
        missed.push(format!("{}: {got:?}, not {:?}", case.q, case.want));
    }
    println!(
        "{passed}/40, {wrong} wrong attributions\n{}",
        missed.join("\n")
    );
    assert!(passed >= 34 && wrong == 0, "{passed}/40, {wrong} wrong");
}

#[test]
fn a_corrected_note_is_found_by_the_old_words_too_and_a_discarded_one_is_not() {
    let app = App::open(&dir("ask-words")).unwrap();
    let now = nov(16, 9, 0);
    let id = app.capture("Chiamare il veterinario", now).unwrap().note.id;
    app.edit(&id, "Sentire il dottor Bianchi", now).unwrap();
    let ask = |q: &str| app.ask(q, now).unwrap().found.len();
    assert_eq!((ask("veterinario"), ask("dottor bianchi")), (1, 1));
    assert_eq!(ask("perché \" OR * ( NEAR"), 0, "words are never a query");
    app.cancel(&id, now + Duration::hours(1)).unwrap();
    assert_eq!(ask("veterinario"), 0);
}
