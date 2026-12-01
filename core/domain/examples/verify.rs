//! `cargo run -p regia-domain --features synthetic --example verify -- --store target/demo-store.jsonl --circle <uuid-v7> [--audit-store ...] [--reminder-store ...] [--raw ...]`
//!
//! Reads the JSONL stores produced by the demo examples and prints a PASS/FAIL report with
//! counts. It writes nothing to the stores; `--raw` only appends the report to a text file for
//! the handoff protocol. This is a demo checker, not a product, a storage decision or an ADR.

use std::{env, path::PathBuf, process::ExitCode};

use regia_domain::{
    CircleId,
    synthetic::{
        jsonl::append_line,
        verify::{VerifyInput, verify_stores},
    },
};

struct Args {
    store: PathBuf,
    circle: CircleId,
    audit_store: Option<PathBuf>,
    reminder_store: Option<PathBuf>,
    raw: Option<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let mut store = None;
    let mut circle = None;
    let mut audit_store = None;
    let mut reminder_store = None;
    let mut raw = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--store" => store = Some(PathBuf::from(value("--store")?)),
            "--circle" => {
                let text = value("--circle")?;
                circle = Some(
                    text.parse::<CircleId>()
                        .map_err(|_| "--circle must be a UUIDv7".to_owned())?,
                );
            }
            "--audit-store" => audit_store = Some(PathBuf::from(value("--audit-store")?)),
            "--reminder-store" => {
                reminder_store = Some(PathBuf::from(value("--reminder-store")?));
            }
            "--raw" => raw = Some(PathBuf::from(value("--raw")?)),
            _ => return Err("unknown argument".to_owned()),
        }
    }
    let store = store.ok_or("--store is required")?;
    let circle = circle.ok_or("--circle is required")?;
    if audit_store.as_ref().is_some_and(|path| *path == store) {
        return Err("--audit-store must differ from --store".to_owned());
    }
    if reminder_store.as_ref().is_some_and(|path| {
        *path == store || audit_store.as_ref().is_some_and(|audit| *path == *audit)
    }) {
        return Err("--reminder-store must differ from --store and --audit-store".to_owned());
    }
    if raw.as_ref().is_some_and(|path| {
        *path == store
            || audit_store.as_ref().is_some_and(|audit| *path == *audit)
            || reminder_store
                .as_ref()
                .is_some_and(|reminder| *path == *reminder)
    }) {
        return Err("--raw must differ from the stores".to_owned());
    }
    Ok(Args {
        store,
        circle,
        audit_store,
        reminder_store,
        raw,
    })
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(value) => value,
        Err(e) => {
            eprintln!("verify: {e}");
            eprintln!(
                "usage: verify --store <file.jsonl> --circle <uuid-v7> [--audit-store <file.jsonl>] [--reminder-store <file.jsonl>] [--raw <file.txt>]"
            );
            return ExitCode::from(2);
        }
    };

    let report = match verify_stores(VerifyInput {
        store: &args.store,
        circle: args.circle,
        audit_store: args.audit_store.as_deref(),
        reminder_store: args.reminder_store.as_deref(),
    }) {
        Ok(value) => value,
        Err(e) => {
            eprintln!("verify: {e}");
            return ExitCode::FAILURE;
        }
    };
    let rendered = report.render(VerifyInput {
        store: &args.store,
        circle: args.circle,
        audit_store: args.audit_store.as_deref(),
        reminder_store: args.reminder_store.as_deref(),
    });
    if let Some(path) = &args.raw
        && let Err(e) = rendered
            .lines()
            .try_for_each(|line| append_line(path, line))
    {
        eprintln!("verify: cannot write raw report: {e}");
        return ExitCode::FAILURE;
    }
    print!("{rendered}");
    if report.is_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
