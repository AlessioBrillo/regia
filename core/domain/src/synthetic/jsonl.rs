//! Demo-only helpers for the JSONL stores used by the examples and the slice harness.
//!
//! A malformed line is a refusal and is counted, never silently dropped. These helpers
//! read and append files; they are not a storage or sync decision (ADR-002/003 stay open).

use std::{fs, io::Write as _, path::Path};

use crate::Envelope;

/// Reads a JSONL file as raw lines, preserving each terminator (CRLF included).
///
/// Callers that rewrite a store need the original bytes of untouched lines, so this
/// uses `split_inclusive` rather than `lines`.
///
/// # Errors
///
/// Returns an error when the file cannot be read or is not valid UTF-8.
pub fn read_lines(path: &Path) -> Result<Vec<String>, String> {
    let text =
        fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    Ok(text.split_inclusive('\n').map(str::to_owned).collect())
}

/// Parses one raw line as an envelope, ignoring a trailing LF or CRLF.
///
/// A blank or malformed line yields `None`: the caller must count it as refused.
#[must_use]
pub fn parse_line(line: &str) -> Option<Envelope> {
    serde_json::from_str(line.trim_end_matches(['\r', '\n'])).ok()
}

/// Envelopes read from a JSONL store, with refused lines kept as `None` in file order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonlReport {
    /// Parsed envelopes in file order; `None` marks a line that was refused.
    pub entries: Vec<Option<Envelope>>,
}

impl JsonlReport {
    /// Number of lines that were not valid envelopes.
    #[must_use]
    pub fn refused(&self) -> usize {
        self.entries.iter().filter(|entry| entry.is_none()).count()
    }

    /// Parsed envelopes in file order, skipping refused lines.
    pub fn envelopes(&self) -> impl Iterator<Item = &Envelope> {
        self.entries.iter().flatten()
    }
}

/// Reads and parses a JSONL store, counting malformed lines instead of hiding them.
///
/// # Errors
///
/// Returns an error when the file cannot be read or is not valid UTF-8.
pub fn read_envelopes(path: &Path) -> Result<JsonlReport, String> {
    let lines = read_lines(path)?;
    Ok(JsonlReport {
        entries: lines.iter().map(|line| parse_line(line)).collect(),
    })
}

/// Appends one line to a JSONL store, creating the file if needed.
///
/// # Errors
///
/// Returns an error when the file cannot be opened or written.
pub fn append_line(path: &Path, line: &str) -> Result<(), String> {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    writeln!(file, "{line}").map_err(|e| format!("cannot append {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use time::OffsetDateTime;

    use super::*;
    use crate::{Object, Timestamp, synthetic::capture_text};

    fn path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("regia-jsonl-{}-{name}", std::process::id()))
    }

    fn valid_line() -> String {
        let task = capture_text(
            "Synthetic: call Anna",
            Timestamp(OffsetDateTime::UNIX_EPOCH),
        )
        .expect("synthetic capture");
        serde_json::to_string(&Envelope::new(Object::Task(task)).expect("valid envelope"))
            .expect("serialisation")
    }

    #[test]
    fn refused_lines_are_counted_not_silently_dropped() {
        let file = path("refused.jsonl");
        let _ = fs::remove_file(&file);
        fs::write(&file, format!("{}\n\nnot json\n", valid_line())).expect("write");

        let report = read_envelopes(&file).expect("read");
        assert_eq!(report.entries.len(), 3);
        assert_eq!(report.refused(), 2);
        assert_eq!(report.envelopes().count(), 1);

        fs::remove_file(&file).expect("cleanup");
    }

    #[test]
    fn crlf_terminators_are_parsed_and_preserved_for_rewrites() {
        let file = path("crlf.jsonl");
        let _ = fs::remove_file(&file);
        fs::write(&file, format!("{}\r\n{}\r\n", valid_line(), valid_line())).expect("write");

        let lines = read_lines(&file).expect("read");
        assert!(lines.iter().all(|line| line.ends_with("\r\n")));
        let report = read_envelopes(&file).expect("parse");
        assert_eq!(report.refused(), 0);
        assert_eq!(report.envelopes().count(), 2);

        fs::remove_file(&file).expect("cleanup");
    }

    #[test]
    fn a_missing_store_is_an_error() {
        let file = path("missing.jsonl");
        let _ = fs::remove_file(&file);
        assert!(read_envelopes(&file).is_err());
    }

    #[test]
    fn append_line_creates_the_store_and_preserves_existing_lines() {
        let file = path("append.jsonl");
        let _ = fs::remove_file(&file);
        append_line(&file, "first").expect("first append");
        append_line(&file, "second").expect("second append");

        assert_eq!(read_lines(&file).expect("read"), ["first\n", "second\n"]);

        fs::remove_file(&file).expect("cleanup");
    }

    #[test]
    fn read_lines_keeps_a_final_line_without_a_terminator() {
        let file = path("terminator.jsonl");
        let _ = fs::remove_file(&file);
        fs::write(&file, "a\nb").expect("write");

        assert_eq!(read_lines(&file).expect("read"), ["a\n", "b"]);

        fs::remove_file(&file).expect("cleanup");
    }
}
