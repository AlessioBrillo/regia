//! `cargo run -p regia-domain --features synthetic --example reminders -- --reminder-store target/demo-reminders.jsonl --circle <uuid-v7> --owner <uuid-v7> [--now <rfc3339>]`
//!
//! Read-only, circle- and owner-scoped view of the content-free reminder store. It writes nothing.
//! `--now` is UTC only: IANA zones and DST belong to WF-05 and are not decided here. This is a demo
//! inspection tool, not a scheduler, access control or a workflow-runtime decision (ADR-007 stays
//! open).

use std::{env, path::PathBuf, process::ExitCode};

use regia_domain::{
    CircleId, PrincipalId, Timestamp,
    synthetic::inspect::{ReminderView, inspect_reminders},
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

struct Args {
    reminder_store: PathBuf,
    circle: CircleId,
    owner: PrincipalId,
    now: Timestamp,
}

fn parse_now(raw: &str) -> Result<Timestamp, String> {
    let parsed =
        OffsetDateTime::parse(raw, &Rfc3339).map_err(|e| format!("--now must be RFC 3339: {e}"))?;
    Ok(Timestamp(parsed))
}

fn parse_args() -> Result<Args, String> {
    let mut reminder_store = None;
    let mut circle = None;
    let mut owner = None;
    let mut now = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--reminder-store" => reminder_store = Some(PathBuf::from(value("--reminder-store")?)),
            "--circle" => {
                let text = value("--circle")?;
                circle = Some(
                    text.parse::<CircleId>()
                        .map_err(|_| "--circle must be a UUIDv7".to_owned())?,
                );
            }
            "--owner" => {
                let text = value("--owner")?;
                owner = Some(
                    text.parse::<PrincipalId>()
                        .map_err(|_| "--owner must be a UUIDv7".to_owned())?,
                );
            }
            "--now" => now = Some(parse_now(&value("--now")?)?),
            _ => return Err("unknown argument".to_owned()),
        }
    }
    Ok(Args {
        reminder_store: reminder_store.ok_or("--reminder-store is required")?,
        circle: circle.ok_or("--circle is required")?,
        owner: owner.ok_or("--owner is required")?,
        now: now.unwrap_or(Timestamp(OffsetDateTime::now_utc())),
    })
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(value) => value,
        Err(e) => {
            eprintln!("reminders: {e}");
            eprintln!(
                "usage: reminders --reminder-store <file.jsonl> --circle <uuid-v7> --owner <uuid-v7> [--now <rfc3339>]"
            );
            return ExitCode::from(2);
        }
    };

    let view: ReminderView =
        match inspect_reminders(&args.reminder_store, args.circle, args.owner, args.now) {
            Ok(value) => value,
            Err(e) => {
                eprintln!("reminders: {e}");
                return ExitCode::FAILURE;
            }
        };
    print!("{}", view.render());
    if view.is_clean() {
        ExitCode::SUCCESS
    } else {
        eprintln!("reminders: refused lines present");
        ExitCode::FAILURE
    }
}
