//! How long one change and one reading take as the store grows (ADR-002: a change under 50 ms at p95 on a phone).
//! `cargo run -p regia-app --release --example store_bench -- <empty directory>`. Synthetic notes. The same binary built
//! for Android runs on a phone from `adb shell`, in `/data/local/tmp`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::{
    path::Path,
    time::{Duration, Instant},
};

use regia_app::App;
use time::OffsetDateTime;

/// p50 and p95 in milliseconds.
fn spread(mut all: Vec<Duration>) -> String {
    all.sort_unstable();
    let at = |p: usize| all[all.len() * p / 100].as_secs_f64() * 1000.0;
    format!("{:6.1} / {:6.1}", at(50), at(95))
}

fn main() {
    let dir = std::env::args().nth(1).expect("an empty directory");
    let app = App::open(Path::new(&dir)).unwrap();
    assert!(
        app.notes().unwrap().is_empty() && app.audit().unwrap().is_empty(),
        "not empty"
    );
    let now = OffsetDateTime::from_unix_timestamp(1_765_350_000).unwrap();
    println!(
        "notes | capture p50 / p95 ms | done p50 / p95 ms | open notes, first / again ms | list and proposals ms"
    );
    let mut stored = 0;
    // One note in ten stays open, like in a real home; the closed ones are the history that grows.
    for size in [100, 1000, 5000] {
        let (mut capture, mut complete) = (vec![], vec![]);
        while stored < size {
            let t = Instant::now();
            let id = app
                .capture("Chiamare il dentista per la visita di controllo", now)
                .unwrap()
                .note
                .id;
            capture.push(t.elapsed());
            if stored % 10 != 0 {
                let t = Instant::now();
                app.complete(&id, now).unwrap();
                complete.push(t.elapsed());
            }
            stored += 1;
        }
        // The last hundred: the ones made with the store at this size.
        let last = |v: &[Duration]| spread(v[v.len().saturating_sub(100)..].to_vec());
        let t = Instant::now();
        app.notes().unwrap();
        let notes = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        app.notes().unwrap();
        let again = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        app.list().unwrap();
        app.suggestions(now).unwrap();
        let shop = t.elapsed().as_secs_f64() * 1000.0;
        println!(
            "{size:5} | {} | {} | {notes:6.1} / {again:6.1} | {shop:6.1}",
            last(&capture),
            last(&complete)
        );
    }
}
