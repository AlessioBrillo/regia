//! The message set and its score: the floor of the rules, and what is refused in a model's answer. No network.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use regia_spike_ai01::messages::{Part, Reader, answer, cases, passes, wrong_time};

#[test]
fn the_message_set_is_sound() {
    let cases = cases().unwrap();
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
        for c in cases().unwrap().iter().filter(|c| c.set == set) {
            let got = Reader::Rules.read(&c.input, c.now().unwrap()).unwrap();
            pass += usize::from(passes(&got, &c.parts));
            wrong += usize::from(wrong_time(&got, &c.parts));
        }
        println!("{set}: {pass}/40 pass, {wrong} confident wrong times");
        assert_eq!(wrong, 0, "{set}: a wrong time without a doubt");
        assert!(pass >= floor, "{set}: {pass} is below {floor}");
    }
}

#[test]
fn a_models_answer_is_checked_against_the_message() {
    let input = "Festa sabato dalle 16 alle 19";
    let ok =
        r#"{"parts":[{"text":"Festa sabato dalle 16 alle 19","day":"2026-11-21","time":"16:00"}]}"#;
    let got = answer(ok, input).unwrap();
    let want = [Part {
        day: Some("2026-11-21".into()),
        time: Some("16:00".into()),
        ..Part::default()
    }];
    assert!(passes(&got, &want) && !wrong_time(&got, &want));
    let late = answer(&ok.replace("16:00", "19:00"), input).unwrap();
    assert!(!passes(&late, &want) && wrong_time(&late, &want));
    assert!(answer(&format!("```json\n{ok}\n```"), input).is_ok());
    for bad in [
        ok.replace("Festa", "Cena"),
        ok.replace("2026-11-21", "2026-11-31"),
        ok.replace("16:00", "26:00"),
        ok.replace(r#""text":"#, r#""note":"#),
        ok.replace(r#""time":"#, r#""run":"#),
        ok[..ok.len() - 4].to_owned(),
        "{}".to_owned(),
    ] {
        assert!(answer(&bad, input).is_err(), "{bad}");
    }
}
