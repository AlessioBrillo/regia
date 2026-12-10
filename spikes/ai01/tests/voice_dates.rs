//! `norm-1` + R0 on the VOX-01 scripts, written in words as speech-to-text writes them.
//!
//! Asserts the reminder cases a person will read in HT-09 and prints how many scripts got a date. The count is a
//! metric, not a gate: the scripts were written for speech-to-text, not for extraction.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use regia_spike_ai01::due::{Due, propose_due};
use time::{Date, Duration, Month, OffsetDateTime, Time, UtcOffset};

/// Monday 2026-12-07 18:00 at +01:00.
fn now() -> OffsetDateTime {
    Date::from_calendar_date(2026, Month::December, 7)
        .unwrap()
        .with_time(Time::from_hms(18, 0, 0).unwrap())
        .assume_offset(UtcOffset::from_hms(1, 0, 0).unwrap())
}

fn scripts() -> Vec<(String, String, String)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/experiments/vox-01/golden/scripts-v1.jsonl"
    );
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            let s = |k: &str| v[k].as_str().unwrap().to_owned();
            (s("id"), s("category"), s("text"))
        })
        .collect()
}

#[test]
fn reminder_scripts_get_the_expected_instant() {
    let now = now();
    let tomorrow_ten = (now.date() + Duration::days(1))
        .with_time(Time::from_hms(10, 0, 0).unwrap())
        .assume_offset(now.offset());
    let expected = [
        ("it-001", tomorrow_ten),
        ("en-001", tomorrow_ten),
        ("it-005", now + Duration::hours(2)),
        ("en-005", now + Duration::hours(2)),
    ];
    let all = scripts();
    for (id, want) in expected {
        let (_, _, text) = all.iter().find(|(i, _, _)| i == id).unwrap();
        match propose_due(text, now) {
            Due::At { at, .. } => assert_eq!(at, want, "{id}"),
            other => panic!("{id}: {other:?}"),
        }
    }
    let mut dated = 0;
    let mut total = 0;
    for (id, cat, text) in &all {
        if cat == "canary" {
            continue;
        }
        total += 1;
        let due = propose_due(text, now);
        if matches!(due, Due::At { .. } | Due::Day { .. }) {
            dated += 1;
        }
        println!("{id} {cat}: {due:?}");
    }
    println!("scripts with a proposed date: {dated} of {total} (metric, not a gate)");
}
