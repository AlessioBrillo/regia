//! Scoring and parsing checks for VOX-01, plus the frozen golden scripts.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use regia_spike_vox01::{
    Transcript, check_wav_format, normalize, number_words, parse_vosk_lines, parse_whisper_json,
    sha256_hex, vosk_decode_ms, wav_duration_ms, whisper_inference_ms, word_errors,
};

fn words(s: &str, lang: &str) -> Vec<String> {
    normalize(s, lang)
}

#[test]
fn normalisation_follows_the_frozen_rules() {
    assert_eq!(
        words("L'ufficio, DOMANI: ore 10!", "it"),
        ["l", "ufficio", "domani", "ore", "dieci"]
    );
    assert_eq!(
        words("Twenty-one e-mails at 3.", "en"),
        ["twenty", "one", "e", "mails", "at", "three"]
    );
    // Beyond 99 a digit string stays as it is and will count as an error.
    assert_eq!(words("room 120", "en"), ["room", "120"]);
    // NFC: a combining accent equals the precomposed letter.
    assert_eq!(words("caffe\u{301}", "it"), words("caffé", "it"));
}

#[test]
fn spelled_numbers() {
    assert_eq!(number_words(21, "it").unwrap(), "ventuno");
    assert_eq!(number_words(28, "it").unwrap(), "ventotto");
    assert_eq!(number_words(33, "it").unwrap(), "trentatré");
    assert_eq!(number_words(45, "en").unwrap(), "forty five");
    assert_eq!(number_words(100, "en"), None);
}

#[test]
fn word_error_rate_counts_substitutions_deletions_insertions() {
    let r = words("remind me to call the dentist", "en");
    assert_eq!(word_errors(&r, &r), (0, 6));
    assert_eq!(
        word_errors(&r, &words("remind me to call dentist", "en")),
        (1, 6)
    );
    assert_eq!(
        word_errors(&r, &words("remind me to call a dentist", "en")),
        (1, 6)
    );
    assert_eq!(
        word_errors(&r, &words("remind us to call the dentist", "en")),
        (1, 6)
    );
    assert_eq!(word_errors(&r, &[]), (6, 6));
    assert_eq!(word_errors(&[], &words("hello", "en")), (1, 0));
}

#[test]
fn whisper_output_and_timings_parse() {
    let seg = parse_whisper_json(include_str!("fixtures/whisper.json")).unwrap();
    assert_eq!(seg.len(), 2);
    assert_eq!((seg[0].start_ms, seg[0].end_ms), (0, 2400));
    assert_eq!(seg[1].text, "tomorrow at 10.");
    let ms = whisper_inference_ms(include_str!("fixtures/whisper.stderr")).unwrap();
    assert!((ms - 1490.5).abs() < 1e-6);
    assert!(parse_whisper_json("{}").is_err());
}

#[test]
fn vosk_output_parses_and_skips_empty_results() {
    let seg = parse_vosk_lines(include_str!("fixtures/vosk.out")).unwrap();
    assert_eq!(seg.len(), 2);
    assert_eq!((seg[0].start_ms, seg[0].end_ms), (120, 2610));
    assert_eq!((seg[1].start_ms, seg[1].end_ms), (3000, 4250));
    assert_eq!(vosk_decode_ms("noise\ndecode_ms=812.5\n"), Some(812.5));
    assert!(parse_vosk_lines("not json").is_err());
}

#[test]
fn wav_duration_from_header() {
    // 16 kHz mono PCM16: byte rate 32000; 16000 data bytes = 500 ms.
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36_u32 + 16_000).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&[1, 0, 1, 0]);
    wav.extend_from_slice(&16_000_u32.to_le_bytes());
    wav.extend_from_slice(&32_000_u32.to_le_bytes());
    wav.extend_from_slice(&[2, 0, 16, 0]);
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&16_000_u32.to_le_bytes());
    assert_eq!(wav_duration_ms(&wav).unwrap(), 500);
    assert!(wav_duration_ms(b"nope").is_err());
}

#[test]
fn transcript_schema_is_strict_and_hashes_are_hex() {
    let t = Transcript {
        audio_sha256: sha256_hex(b"abc"),
        runtime: "whisper:base".into(),
        lang: "en".into(),
        segments: vec![],
    };
    assert_eq!(
        t.audio_sha256,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let json = serde_json::to_string(&t).unwrap();
    assert_eq!(serde_json::from_str::<Transcript>(&json).unwrap(), t);
    let extra = json.replace('{', "{\"x\":1,");
    assert!(serde_json::from_str::<Transcript>(&extra).is_err());
}

#[test]
fn golden_scripts_match_the_frozen_rules() {
    let text = include_str!("../../../docs/experiments/vox-01/golden/scripts-v1.jsonl");
    let rows: Vec<serde_json::Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(rows.len(), 62);
    for lang in ["it", "en"] {
        let in_lang: Vec<_> = rows.iter().filter(|r| r["lang"] == lang).collect();
        assert_eq!(in_lang.len(), 31, "30 scripts and one canary in {lang}");
        let count = |cat: &str| in_lang.iter().filter(|r| r["category"] == cat).count();
        assert_eq!(
            [
                count("reminder"),
                count("work"),
                count("home"),
                count("note"),
                count("ambiguous"),
                count("canary")
            ],
            [7, 7, 6, 6, 4, 1]
        );
    }
    for r in &rows {
        let id = r["id"].as_str().unwrap();
        let t = r["text"].as_str().unwrap();
        assert_eq!(t.contains("CANARY-"), r["category"] == "canary", "{id}");
        assert!(
            r["category"] == "canary" || !t.chars().any(|c| c.is_ascii_digit()),
            "{id}: scripts spell numbers out"
        );
    }
}

#[test]
fn only_16_khz_mono_pcm16_is_accepted() {
    let wav = |channels: u16, rate: u32| {
        let mut b = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0".to_vec();
        b.extend(channels.to_le_bytes());
        b.extend(rate.to_le_bytes());
        b.extend((rate * u32::from(channels) * 2).to_le_bytes());
        b.extend((channels * 2).to_le_bytes());
        b.extend(b"\x10\0data\x02\0\0\0\0\0");
        b
    };
    assert_eq!(check_wav_format(&wav(1, 16_000)), Ok(()));
    assert!(
        check_wav_format(&wav(2, 16_000))
            .unwrap_err()
            .contains("ffmpeg")
    );
    assert!(check_wav_format(&wav(1, 44_100)).is_err());
}
