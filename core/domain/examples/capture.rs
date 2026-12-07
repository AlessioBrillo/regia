//! `cargo run -p regia-domain --features synthetic --example capture -- --text "..." --store target/demo-store.jsonl`
//!
//! Captures synthetic text as one JSON `Envelope` per line, appended to `--store`.
//! With `--transcript <file.json>` (a VOX-01 transcript) a voice note is captured instead: a `Source` of kind
//! `voice` and a task citing the time span of the audio. Without `--text`, the text is read from stdin. Demo only: no real data, no storage decision.

use std::{
    env,
    io::{self, Read},
    path::PathBuf,
    process::ExitCode,
};

use regia_domain::{
    CircleId, Envelope, Object, PrincipalId, Timestamp,
    synthetic::{capture_text_with_source, capture_voice_in_circle, jsonl::append_line},
};
use time::OffsetDateTime;

struct Args {
    text: Option<String>,
    store: PathBuf,
    circle: Option<CircleId>,
    transcript: Option<PathBuf>,
}

/// The part of a VOX-01 transcript file this example needs; the schema is not ratified by the domain.
#[derive(serde::Deserialize)]
struct TranscriptFile {
    segments: Vec<Segment>,
}

#[derive(serde::Deserialize)]
struct Segment {
    start_ms: u32,
    end_ms: u32,
    text: String,
}

fn parse_args() -> Result<Args, String> {
    let mut text = None;
    let mut store = None;
    let mut circle = None;
    let mut transcript = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--text" => text = Some(args.next().ok_or("--text needs a value")?),
            "--store" => store = Some(PathBuf::from(args.next().ok_or("--store needs a value")?)),
            "--transcript" => {
                transcript = Some(PathBuf::from(
                    args.next().ok_or("--transcript needs a value")?,
                ));
            }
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
    if text.is_some() && transcript.is_some() {
        return Err("--text and --transcript are exclusive".to_owned());
    }
    Ok(Args {
        text,
        store,
        circle,
        transcript,
    })
}

/// The text to capture: `--text`, else all of stdin.
fn read_text(given: Option<String>) -> Result<String, String> {
    let text = if let Some(t) = given {
        t
    } else {
        let mut s = String::new();
        io::stdin()
            .read_to_string(&mut s)
            .map_err(|e| format!("cannot read stdin: {e}"))?;
        s
    };
    Ok(text.trim_end_matches(['\r', '\n']).to_owned())
}

/// A voice note: the segments joined into one text, and the span from the first start to the last end.
fn read_voice(path: &std::path::Path) -> Result<(String, (u32, u32)), String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("cannot read transcript: {e}"))?;
    let file: TranscriptFile =
        serde_json::from_str(&raw).map_err(|e| format!("invalid transcript: {e}"))?;
    let (first, last) = file
        .segments
        .first()
        .zip(file.segments.last())
        .ok_or("transcript has no segments")?;
    let span = (first.start_ms, last.end_ms);
    let text = file
        .segments
        .iter()
        .map(|s| s.text.trim())
        .collect::<Vec<_>>()
        .join(" ");
    Ok((text, span))
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("capture: {e}");
            eprintln!(
                "usage: capture --store <file.jsonl> [--circle <uuid-v7>] [--text <text> | --transcript <file.json>] (stdin if neither)"
            );
            return ExitCode::from(2);
        }
    };

    let Args {
        text: given,
        store,
        circle,
        transcript,
    } = args;
    let circle = circle.unwrap_or_else(CircleId::new);
    let at = Timestamp(OffsetDateTime::now_utc());
    // Synthetic demo: the capturing principal is not a stored identity, so each capture gets a new one.
    let by = PrincipalId::new();
    let captured = match transcript {
        Some(path) => read_voice(&path).and_then(|(text, span)| {
            capture_voice_in_circle(&text, span, circle, at, by)
                .map_err(|e| format!("refused: {e}"))
        }),
        None => read_text(given).and_then(|text| {
            capture_text_with_source(&text, circle, at, by).map_err(|e| format!("refused: {e}"))
        }),
    };
    let (source, task) = match captured {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("capture: {e}");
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
