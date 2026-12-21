//! VOX-01 spike: scoring and parsing for offline speech-to-text, per the frozen rules in
//! `docs/experiments/vox-01/rules-increment-1.md`. No STT runs here: the example drives containers.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

/// One transcribed stretch of audio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segment {
    /// Start, milliseconds from the beginning of the audio.
    pub start_ms: u64,
    /// End, milliseconds from the beginning of the audio.
    pub end_ms: u64,
    /// The text of the segment.
    pub text: String,
}

/// The transcript file the domain `capture --transcript` example reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transcript {
    /// Hex SHA-256 of the audio file: the link back to the audio, which is never copied into the store.
    pub audio_sha256: String,
    /// Runtime and model, e.g. `whisper:base`.
    pub runtime: String,
    /// `it` or `en`.
    pub lang: String,
    /// Time-stamped segments.
    pub segments: Vec<Segment>,
}

/// Hex SHA-256 of some bytes.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, b| {
            let _ = write!(hex, "{b:02x}");
            hex
        })
}

const IT_UNITS: [&str; 20] = [
    "zero",
    "uno",
    "due",
    "tre",
    "quattro",
    "cinque",
    "sei",
    "sette",
    "otto",
    "nove",
    "dieci",
    "undici",
    "dodici",
    "tredici",
    "quattordici",
    "quindici",
    "sedici",
    "diciassette",
    "diciotto",
    "diciannove",
];
const IT_TENS: [&str; 10] = [
    "",
    "",
    "venti",
    "trenta",
    "quaranta",
    "cinquanta",
    "sessanta",
    "settanta",
    "ottanta",
    "novanta",
];
const EN_UNITS: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const EN_TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

/// Spoken form of an integer 0..=99, space separated; `None` outside that range.
#[must_use]
pub fn number_words(n: u32, lang: &str) -> Option<String> {
    if n > 99 {
        return None;
    }
    let (units, tens) = if lang == "it" {
        (&IT_UNITS, &IT_TENS)
    } else {
        (&EN_UNITS, &EN_TENS)
    };
    if n < 20 {
        return Some(units[n as usize].to_owned());
    }
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    if u == 0 {
        return Some(tens[t].to_owned());
    }
    if lang == "it" {
        // Italian elides the final vowel before "uno" and "otto"; a final "tre" takes an accent.
        let head = if u == 1 || u == 8 {
            &tens[t][..tens[t].len() - 1]
        } else {
            tens[t]
        };
        let tail = if u == 3 { "tré" } else { units[u] };
        Some(format!("{head}{tail}"))
    } else {
        Some(format!("{} {}", tens[t], units[u]))
    }
}

/// Words of a text under the frozen normalisation: NFC, lower case, apostrophes and hyphens as spaces,
/// other non-alphanumerics removed, integers 0..=99 spelled out.
#[must_use]
pub fn normalize(text: &str, lang: &str) -> Vec<String> {
    let cleaned: String = text
        .nfc()
        .flat_map(char::to_lowercase)
        .filter_map(|c| match c {
            '\'' | '’' | '-' => Some(' '),
            c if c.is_alphanumeric() || c.is_whitespace() => Some(c),
            _ => None,
        })
        .collect();
    cleaned
        .split_whitespace()
        .flat_map(|w| {
            let spelled = w
                .parse::<u32>()
                .ok()
                .and_then(|n| number_words(n, lang))
                .unwrap_or_else(|| w.to_owned());
            spelled
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Word-level edit distance (substitutions + deletions + insertions) and the reference length.
#[must_use]
pub fn word_errors(reference: &[String], hypothesis: &[String]) -> (usize, usize) {
    let mut prev: Vec<usize> = (0..=hypothesis.len()).collect();
    for (i, r) in reference.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, h) in hypothesis.iter().enumerate() {
            let cost = usize::from(r != h);
            cur.push((prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    (prev[hypothesis.len()], reference.len())
}

#[derive(Deserialize)]
struct WhisperOffsets {
    from: u64,
    to: u64,
}
#[derive(Deserialize)]
struct WhisperItem {
    offsets: WhisperOffsets,
    text: String,
}
#[derive(Deserialize)]
struct WhisperJson {
    transcription: Vec<WhisperItem>,
}

/// Segments from the JSON written by `whisper-cli --output-json` (`transcription[].offsets/text`).
///
/// # Errors
/// The JSON does not have that shape.
pub fn parse_whisper_json(json: &str) -> Result<Vec<Segment>, String> {
    let parsed: WhisperJson = serde_json::from_str(json).map_err(|e| e.to_string())?;
    Ok(parsed
        .transcription
        .into_iter()
        .map(|i| Segment {
            start_ms: i.offsets.from,
            end_ms: i.offsets.to,
            text: i.text.trim().to_owned(),
        })
        .collect())
}

/// Inference time in ms from whisper.cpp's stderr: `total time` minus `load time`.
#[must_use]
pub fn whisper_inference_ms(stderr: &str) -> Option<f64> {
    let get = |key: &str| {
        stderr.lines().find_map(|l| {
            let rest = l.split_once(key)?.1.trim_start_matches([' ', '=']).trim();
            rest.split_whitespace().next()?.parse::<f64>().ok()
        })
    };
    Some(get("total time")? - get("load time")?)
}

#[derive(Deserialize)]
struct VoskWord {
    start: f64,
    end: f64,
}
#[derive(Deserialize)]
struct VoskLine {
    #[serde(default)]
    text: String,
    #[serde(default)]
    result: Vec<VoskWord>,
}

/// Segments from the wrapper's stdout: one Vosk `Result()` JSON per line (seconds, with word timings).
///
/// # Errors
/// A non-empty line is not JSON of that shape.
pub fn parse_vosk_lines(out: &str) -> Result<Vec<Segment>, String> {
    let mut segments = Vec::new();
    for line in out.lines().filter(|l| !l.trim().is_empty()) {
        let v: VoskLine = serde_json::from_str(line).map_err(|e| e.to_string())?;
        if let (Some(first), Some(last)) = (v.result.first(), v.result.last()) {
            segments.push(Segment {
                start_ms: ms(first.start),
                end_ms: ms(last.end),
                text: v.text,
            });
        }
    }
    Ok(segments)
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn ms(seconds: f64) -> u64 {
    (seconds * 1000.0).round().max(0.0) as u64
}

/// Decoding time in ms from the Vosk wrapper's stderr line `decode_ms=<n>`.
#[must_use]
pub fn vosk_decode_ms(stderr: &str) -> Option<f64> {
    stderr
        .lines()
        .find_map(|l| l.strip_prefix("decode_ms=")?.trim().parse().ok())
}

/// The rules fix the input to 16 kHz mono PCM16; another format would silently degrade a runtime.
///
/// # Errors
/// Not a WAV file or another format; the message says how to convert it.
pub fn check_wav_format(bytes: &[u8]) -> Result<(), String> {
    wav_duration_ms(bytes)?;
    // PCM (1), 1 channel, 16000 Hz, 32000 bytes/s, block 2, 16 bit.
    let wanted: &[u8] = &[1, 0, 1, 0, 0x80, 0x3e, 0, 0, 0, 0x7d, 0, 0, 2, 0, 16, 0];
    let fmt = bytes.windows(4).position(|w| w == b"fmt ");
    if fmt.and_then(|i| bytes.get(i + 8..i + 24)) == Some(wanted) {
        return Ok(());
    }
    Err(
        "not 16 kHz mono PCM16; convert with: ffmpeg -i IN -ar 16000 -ac 1 -c:a pcm_s16le OUT.wav"
            .to_owned(),
    )
}

/// Audio duration in ms from a RIFF/WAVE file: scans chunks for `fmt ` and `data` (PCM only).
///
/// # Errors
/// Not a PCM WAV file, or the header is truncated.
pub fn wav_duration_ms(bytes: &[u8]) -> Result<u64, String> {
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a RIFF/WAVE file".to_owned());
    }
    let u32_at = |i: usize| -> Result<u64, String> {
        bytes
            .get(i..i + 4)
            .map(|b| u64::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]])))
            .ok_or_else(|| "truncated header".to_owned())
    };
    let (mut pos, mut byte_rate) = (12_usize, 0_u64);
    while pos + 8 <= bytes.len() {
        let size = u32_at(pos + 4)?;
        match &bytes[pos..pos + 4] {
            b"fmt " => byte_rate = u32_at(pos + 16)?,
            b"data" if byte_rate > 0 => return Ok(size * 1000 / byte_rate),
            _ => {}
        }
        pos += 8 + usize::try_from(size + (size & 1)).map_err(|e| e.to_string())?;
    }
    Err("no data chunk after a fmt chunk".to_owned())
}
