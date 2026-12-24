//! `cargo run -p regia-spike-ai01 --example extract -- --store target/demo-store.jsonl --circle <uuid-v7> --utc-offset +01:00 [--now <rfc3339>]`
//!
//! Demo-only step between capture and act: for each visible task without a due date, proposes one from the note
//! (`norm-1` + `r0-rules-1`, offline and deterministic), asks a person to confirm it, and rewrites the store
//! atomically. When the note gives a day without a time, the person types the time (Enter = 09:00). Nothing is
//! written without a `y`. `--utc-offset` is the person's local offset: a container clock is UTC, and "domani alle
//! dieci" means ten o'clock where the person is. No IANA zone and no runtime choice (ADR-008/009 stay proposed).

use std::{
    collections::HashMap,
    env,
    io::{self, Write as _},
    path::PathBuf,
    process::ExitCode,
};

use regia_domain::{
    CircleId, Envelope, Object, ReadDecision, ReadView, Task, Timestamp,
    synthetic::{
        confirm_due,
        jsonl::{parse_line, read_lines, rewrite_lines},
    },
};
use regia_spike_ai01::due::{Due, PIPELINE, hh_mm, propose_due};
use time::{OffsetDateTime, Time, UtcOffset, format_description::well_known::Rfc3339};

struct Args {
    store: PathBuf,
    circle: CircleId,
    now: OffsetDateTime,
}

/// `+01:00`, `-05:30`, `Z`.
fn parse_offset(raw: &str) -> Result<UtcOffset, String> {
    let bad = || format!("--utc-offset must look like +01:00, got {raw:?}");
    if raw == "Z" {
        return Ok(UtcOffset::UTC);
    }
    let (sign, rest) = match raw.split_at_checked(1) {
        Some(("+", r)) => (1, r),
        Some(("-", r)) => (-1, r),
        _ => return Err(bad()),
    };
    let (h, m) = rest.split_once(':').ok_or_else(bad)?;
    let h: i8 = h.parse().map_err(|_| bad())?;
    let m: i8 = m.parse().map_err(|_| bad())?;
    UtcOffset::from_hms(sign * h, sign * m, 0).map_err(|_| bad())
}

fn parse_args() -> Result<Args, String> {
    let (mut store, mut circle, mut offset, mut now) = (None, None, None, None);
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--store" => store = Some(PathBuf::from(value()?)),
            "--circle" => {
                circle = Some(
                    value()?
                        .parse::<CircleId>()
                        .map_err(|e| format!("--circle: {e}"))?,
                );
            }
            "--utc-offset" => offset = Some(parse_offset(&value()?)?),
            "--now" => {
                now = Some(
                    OffsetDateTime::parse(&value()?, &Rfc3339)
                        .map_err(|e| format!("--now must be RFC 3339: {e}"))?,
                );
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    // Required, not defaulted: a wrong offset moves every reminder by hours without any visible error.
    let offset = offset.ok_or("--utc-offset is required (your local offset, e.g. +01:00)")?;
    Ok(Args {
        store: store.ok_or("--store is required")?,
        circle: circle.ok_or("--circle is required")?,
        now: now
            .unwrap_or_else(OffsetDateTime::now_utc)
            .to_offset(offset),
    })
}

fn ask(prompt: &str) -> Result<String, String> {
    print!("{prompt}");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .map_err(|e| e.to_string())?;
    Ok(answer.trim().to_owned())
}

/// The instant a person accepts for `task`, or `None` when nothing is to be written.
fn review(task: &Task, now: OffsetDateTime) -> Result<Option<OffsetDateTime>, String> {
    let text = &task.title.value;
    println!("\n{}\ntext: {text}", task.header.id);
    let (day, time, evidence) = match propose_due(text, now) {
        Due::Nothing => {
            println!("no date in the note ({PIPELINE})");
            return Ok(None);
        }
        Due::Ask { reason: why, .. } => {
            println!("not proposed, the rules would ask: {why} ({PIPELINE})");
            return Ok(None);
        }
        Due::At { at, evidence, .. } => (at.date(), Some(at.time()), evidence),
        Due::Day { day, evidence, .. } => (day, None, evidence),
    };
    println!("evidence: \"{evidence}\" ({PIPELINE})");
    let time = if let Some(t) = time {
        t
    } else {
        let typed = ask(&format!(
            "day {day}, no time in the note. time HH:MM [09:00]: "
        ))?;
        if typed.is_empty() {
            Time::from_hms(9, 0, 0).map_err(|e| e.to_string())?
        } else {
            hh_mm(&typed).ok_or("time must be HH:MM")?
        }
    };
    let at = day.with_time(time).assume_offset(now.offset());
    if at <= now {
        println!("proposed {} is not in the future: skipped", rfc3339(at)?);
        return Ok(None);
    }
    let answer = ask(&format!("proposed due: {}  confirm [y/N]: ", rfc3339(at)?))?;
    Ok(answer.eq_ignore_ascii_case("y").then_some(at))
}

fn rfc3339(at: OffsetDateTime) -> Result<String, String> {
    at.format(&Rfc3339).map_err(|e| e.to_string())
}

fn run(args: &Args) -> Result<String, String> {
    let lines = read_lines(&args.store)?;
    let view = ReadView::owner(args.circle);
    let mut replacements = HashMap::new();
    let (mut confirmed, mut skipped, mut withheld, mut refused) = (0, 0, 0, 0);
    for (index, line) in lines.iter().enumerate() {
        let Some(envelope) = parse_line(line) else {
            refused += 1;
            continue;
        };
        // Same view as query: another circle, `restricted` and `secret` are never read.
        if let ReadDecision::Withheld(_) = view.evaluate(&envelope) {
            withheld += 1;
            continue;
        }
        let Object::Task(task) = envelope.object() else {
            continue;
        };
        if task.due.is_some() {
            continue;
        }
        let Some(at) = review(task, args.now)? else {
            skipped += 1;
            continue;
        };
        let task = confirm_due(task, Timestamp(at)).map_err(|e| e.to_string())?;
        let envelope =
            Envelope::new(Object::Task(task)).map_err(|e| format!("invalid object: {e}"))?;
        let new_line =
            serde_json::to_string(&envelope).map_err(|e| format!("serialisation failed: {e}"))?;
        replacements.insert(index, new_line);
        confirmed += 1;
    }
    // Never touch the store when nothing was confirmed.
    if !replacements.is_empty() {
        rewrite_lines(&args.store, &lines, &replacements)?;
    }
    Ok(format!(
        "confirmed: {confirmed}  skipped: {skipped}  withheld: {withheld}  refused: {refused}"
    ))
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("extract: {e}");
            eprintln!(
                "usage: extract --store <file.jsonl> --circle <uuid-v7> --utc-offset <+HH:MM> [--now <rfc3339>]"
            );
            return ExitCode::from(2);
        }
    };
    match run(&args) {
        Ok(summary) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("extract: {e}");
            ExitCode::FAILURE
        }
    }
}
