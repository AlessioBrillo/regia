//! Demo-only helpers for the JSONL stores used by the examples and the slice harness.
//!
//! A malformed line is a refusal and is counted, never silently dropped. These helpers
//! read and append files; they are not a storage or sync decision (ADR-002/003 stay open).

use std::{
    collections::HashMap,
    fs,
    hash::BuildHasher,
    io::Write as _,
    path::{Path, PathBuf},
};

use serde::de::DeserializeOwned;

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

/// Content tokens that must never reach a content-free store or a rendered view.
pub const FORBIDDEN_TOKENS: [&str; 5] = ["Anna", "CANARY-", "payload", "prompt", "\"text\""];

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

/// Parsed values from a content-free store, with counts of what was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentFreeRead<T> {
    /// Clean values in file order.
    pub values: Vec<T>,
    /// Malformed lines, counted rather than silently dropped.
    pub refused: usize,
    /// 1-based line numbers with forbidden content; the tokens themselves are never returned.
    pub forbidden_lines: Vec<usize>,
}

/// Reads a content-free JSONL store.
///
/// Lines containing forbidden tokens are skipped before parsing: they must never reach a view or
/// a report, and the offending token is never returned to the caller.
///
/// # Errors
///
/// Returns an error when the file cannot be read or is not valid UTF-8.
pub fn read_content_free<T: DeserializeOwned>(path: &Path) -> Result<ContentFreeRead<T>, String> {
    let mut values = Vec::new();
    let mut refused = 0usize;
    let mut forbidden_lines = Vec::new();
    for (index, line) in read_lines(path)?.iter().enumerate() {
        if FORBIDDEN_TOKENS.iter().any(|token| line.contains(token)) {
            forbidden_lines.push(index + 1);
            continue;
        }
        match serde_json::from_str::<T>(line.trim_end_matches(['\r', '\n'])) {
            Ok(value) => values.push(value),
            Err(_) => refused += 1,
        }
    }
    Ok(ContentFreeRead {
        values,
        refused,
        forbidden_lines,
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

/// Replaces lines of a store read with [`read_lines`], atomically (temp file, sync, rename).
///
/// `replacements` maps a line index to its new content without terminator; the replaced line keeps its
/// own terminator and untouched lines keep their original bytes (CRLF included).
///
/// # Errors
///
/// Returns an error when the temp file cannot be written or the store cannot be replaced.
pub fn rewrite_lines<S: BuildHasher>(
    store: &Path,
    lines: &[String],
    replacements: &HashMap<usize, String, S>,
) -> Result<(), String> {
    let updated = lines
        .iter()
        .enumerate()
        .map(|(i, line)| match replacements.get(&i) {
            Some(new) => {
                let body = line.trim_end_matches(['\r', '\n']);
                format!("{new}{}", &line[body.len()..])
            }
            None => line.clone(),
        })
        .collect::<String>();
    let temp = PathBuf::from(format!("{}.{}.tmp", store.display(), std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&temp)
        .map_err(|e| format!("cannot write {}: {e}", temp.display()))?;
    file.write_all(updated.as_bytes())
        .map_err(|e| format!("cannot write {}: {e}", temp.display()))?;
    file.sync_all()
        .map_err(|e| format!("cannot sync {}: {e}", temp.display()))?;
    drop(file);
    fs::rename(&temp, store).map_err(|e| {
        let _ = fs::remove_file(&temp);
        format!("cannot replace {}: {e}", store.display())
    })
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

    #[test]
    fn rewrite_keeps_terminators_and_untouched_bytes() {
        let store = path("rewrite.jsonl");
        fs::write(&store, "a\r\nb\nc").expect("write");
        let lines = read_lines(&store).expect("read");
        let replacements = HashMap::from([(0, "A".to_owned()), (2, "C".to_owned())]);
        rewrite_lines(&store, &lines, &replacements).expect("rewrite");
        assert_eq!(fs::read_to_string(&store).expect("read"), "A\r\nb\nC");
        fs::remove_file(&store).expect("cleanup");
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
    fn content_free_reader_skips_forbidden_and_counts_refused() {
        let file = path("content-free.jsonl");
        let _ = fs::remove_file(&file);
        let clean = capture_text("Synthetic: call Bob", Timestamp(OffsetDateTime::UNIX_EPOCH))
            .expect("synthetic capture");
        let clean_line = serde_json::to_string(&Envelope::new(Object::Task(clean)).expect("valid"))
            .expect("serialise");
        fs::write(
            &file,
            format!("{clean_line}\nnot json\n{{\"payload\":\"CANARY-1-1 hidden\"}}\n"),
        )
        .expect("write");

        let read = read_content_free::<Envelope>(&file).expect("read");
        assert_eq!(read.values.len(), 1);
        assert_eq!(read.refused, 1);
        assert_eq!(read.forbidden_lines, [3]);
        fs::remove_file(&file).expect("cleanup");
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
