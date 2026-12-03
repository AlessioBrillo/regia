//! `cargo run -p regia-domain --features synthetic --example audit -- --audit-store target/demo-audit.jsonl --circle <uuid-v7>`
//!
//! Read-only, circle-scoped view of the content-free audit store. It writes nothing: the JSONL
//! store is only read, and the report goes to stdout. This is a demo inspection tool, not access
//! control and not a storage or telemetry decision (ADR-010 stays open).

use std::{env, path::PathBuf, process::ExitCode};

use regia_domain::{
    CircleId,
    synthetic::inspect::{AuditView, inspect_audit},
};

struct Args {
    audit_store: PathBuf,
    circle: CircleId,
}

fn parse_args() -> Result<Args, String> {
    let mut audit_store = None;
    let mut circle = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--audit-store" => audit_store = Some(PathBuf::from(value("--audit-store")?)),
            "--circle" => {
                let text = value("--circle")?;
                circle = Some(
                    text.parse::<CircleId>()
                        .map_err(|_| "--circle must be a UUIDv7".to_owned())?,
                );
            }
            _ => return Err("unknown argument".to_owned()),
        }
    }
    Ok(Args {
        audit_store: audit_store.ok_or("--audit-store is required")?,
        circle: circle.ok_or("--circle is required")?,
    })
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(value) => value,
        Err(e) => {
            eprintln!("audit: {e}");
            eprintln!("usage: audit --audit-store <file.jsonl> --circle <uuid-v7>");
            return ExitCode::from(2);
        }
    };

    let view: AuditView = match inspect_audit(&args.audit_store, args.circle) {
        Ok(value) => value,
        Err(e) => {
            eprintln!("audit: {e}");
            return ExitCode::FAILURE;
        }
    };
    print!("{}", view.render());
    if view.is_clean() {
        ExitCode::SUCCESS
    } else {
        eprintln!("audit: refused lines present");
        ExitCode::FAILURE
    }
}
