//! The message set `messages-v1` (rules in `docs/experiments/ai-01/rules-messages-v1.md`) over the rules of
//! `regia-assist`, read as the app reads a pasted text: split first, then a date and a list for each part.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use regia_assist::{
    due::{Chosen, Due, propose_due},
    list::propose_items,
    parts::split_parts,
};
use serde::Deserialize;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    set: String,
    now: String,
    input: String,
    parts: Vec<Part>,
}

/// What a part says, expected or read.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct Part {
    day: Option<String>,
    time: Option<String>,
    /// What the message leaves out and the app has to say it chose: `day` or `month`.
    chosen: Option<String>,
    ask: bool,
    items: Vec<String>,
}

fn cases() -> Vec<Case> {
    include_str!("../../../docs/experiments/ai-01/golden/messages-v1.jsonl")
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn read(text: &str, now: OffsetDateTime) -> Vec<Part> {
    let parts = split_parts(text, &[], now);
    // One part: the app keeps the whole text.
    let texts: Vec<&str> = match parts.len() {
        0 | 1 => vec![text],
        _ => parts.iter().map(|p| p.text.as_str()).collect(),
    };
    texts
        .into_iter()
        .map(|t| {
            let (day, time, ask, left_out) = match propose_due(t, now) {
                Due::At { at, chosen, .. } => (
                    Some(at.date().to_string()),
                    Some(format!("{:02}:{:02}", at.hour(), at.minute())),
                    false,
                    chosen,
                ),
                Due::Day { day, chosen, .. } => (Some(day.to_string()), None, false, chosen),
                Due::Ask { day, .. } => (day.map(|d| d.to_string()), None, true, None),
                Due::Nothing => (None, None, false, None),
            };
            Part {
                day,
                time,
                chosen: left_out.map(|c| {
                    match c {
                        Chosen::Day => "day",
                        Chosen::Month => "month",
                    }
                    .to_owned()
                }),
                ask,
                items: propose_items(t).map(|i| i.items).unwrap_or_default(),
            }
        })
        .collect()
}

/// A question passes when it is asked; a day it carries must be the right one.
fn matches(got: &Part, want: &Part) -> bool {
    if want.ask {
        return got.ask && (got.day.is_none() || got.day == want.day);
    }
    got == want
}

/// A date and time put forward without a doubt that no part of the message says.
fn dangerous(got: &[Part], want: &[Part]) -> bool {
    got.iter().any(|g| {
        !g.ask
            && g.time.is_some()
            && !want
                .iter()
                .any(|w| !w.ask && w.day == g.day && w.time == g.time)
    })
}

#[test]
fn the_message_set_is_sound() {
    let cases = cases();
    let ids: BTreeSet<_> = cases.iter().map(|c| &c.id).collect();
    assert_eq!(ids.len(), 80);
    for set in ["tune", "held"] {
        assert_eq!(cases.iter().filter(|c| c.set == set).count(), 40, "{set}");
    }
}

/// The scores of 2026-12-24 are the floor. Of the held set only the totals are shown, so that nobody tunes on it.
#[test]
fn the_rules_on_the_message_set() {
    for (set, floor) in [("tune", 40), ("held", 33)] {
        let (mut pass, mut wrong) = (0, 0);
        for c in cases().iter().filter(|c| c.set == set) {
            let got = read(&c.input, OffsetDateTime::parse(&c.now, &Rfc3339).unwrap());
            let ok =
                got.len() == c.parts.len() && got.iter().zip(&c.parts).all(|(g, w)| matches(g, w));
            let bad = dangerous(&got, &c.parts);
            pass += usize::from(ok);
            wrong += usize::from(bad);
            if set == "tune" && !ok {
                println!(
                    "{} {} {}: {got:?}",
                    c.id,
                    if bad { "WRONG" } else { "miss" },
                    c.input
                );
            }
        }
        println!("{set}: {pass}/40 pass, {wrong} confident wrong times");
        assert_eq!(wrong, 0, "{set}: a wrong time without a doubt");
        assert!(pass >= floor, "{set}: {pass} is below {floor}");
    }
}
