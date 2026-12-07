//! `cargo run -p regia-domain --features synthetic --example capture -- --text "..." --store target/demo-store.jsonl`
//!
//! Captures synthetic text as one JSON `Envelope` per line, appended to `--store`.
//! Without `--text`, the text is read from stdin. Demo only: no real data, no storage decision.

use std::{
    env,
    io::{self, Read},
    path::PathBuf,
    process::ExitCode,
};

use regia_domain::{
    CircleId, Envelope, Object, PrincipalId, Timestamp,
    synthetic::{capture_text_with_source, jsonl::append_line},
};
use time::OffsetDateTime;

struct Args {
    text: Option<String>,
    store: PathBuf,
    circle: Option<CircleId>,
}

fn parse_args() -> Result<Args, String> {
    let mut text = None;
    let mut store = None;
    let mut circle = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--text" => text = Some(args.next().ok_or("--text needs a value")?),
            "--store" => store = Some(PathBuf::from(args.next().ok_or("--store needs a value")?)),
            "--circle" => {
                let value = args.next().ok_or("--circle needs a value")?;
                circle = Some(
                    value
                        .parse::<CircleId>()
                        .map_err(|e| format!("--circle: {e}"))?,
                );
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    let store = store.ok_or("--store is required")?;
    Ok(Args {
        text,
        store,
        circle,
    })
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("capture: {e}");
            eprintln!(
                "usage: capture --store <file.jsonl> [--circle <uuid-v7>] [--text <text>] (stdin if no --text)"
            );
            return ExitCode::from(2);
        }
    };

    let Args {
        text: given,
        store,
        circle,
    } = args;
    let text = if let Some(t) = given {
        t
    } else {
        let mut s = String::new();
        if let Err(e) = io::stdin().read_to_string(&mut s) {
            eprintln!("capture: cannot read stdin: {e}");
            return ExitCode::FAILURE;
        }
        s
    };
    let text = text.trim_end_matches(['\r', '\n']);

    let circle = circle.unwrap_or_else(CircleId::new);
    // Synthetic demo: the capturing principal is not a stored identity, so each capture gets a new one.
    let captured = capture_text_with_source(
        text,
        circle,
        Timestamp(OffsetDateTime::now_utc()),
        PrincipalId::new(),
    );
    let (source, task) = match captured {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("capture: refused: {e}");
            return ExitCode::FAILURE;
        }
    };
    let id = task.header.id;
    // Source first, so a reader of the store never sees a citation before what it cites.
    for object in [Object::Source(source), Object::Task(task)] {
        let line = match Envelope::new(object)
            .map_err(|e| format!("invalid object: {e}"))
            .and_then(|e| {
                serde_json::to_string(&e).map_err(|e| format!("serialisation failed: {e}"))
            }) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("capture: {e}");
                return ExitCode::FAILURE;
            }
        };
        if let Err(e) = append_line(&store, &line) {
            eprintln!("capture: {e}");
            return ExitCode::FAILURE;
        }
    }
    println!("captured {id} in circle {circle} -> {}", store.display());
    ExitCode::SUCCESS
}
