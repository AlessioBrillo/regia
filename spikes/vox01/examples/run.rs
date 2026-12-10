//! Runs one STT runtime over the VOX-01 scripts and prints the scoreboard of the frozen rules.
//!
//! `cargo run -p regia-spike-vox01 --release --example run -- --runtime whisper:base --cond clean [--reps 3]
//!  [--limit N] [--audio-dir target/vox01/audio] [--models-dir target/vox01/models] [--out raw.jsonl]
//!  [--transcripts-dir DIR]`, or `--wav FILE --lang it|en --transcripts-dir DIR` for one file (no scoring).
//! Runtimes: `whisper:base`, `whisper:small`, `vosk:small`. Every transcription is `docker run --network none`
//! with the audio mounted read-only. Setup (images, models, TTS audio) is `scripts/setup.sh`, which needs a network;
//! this runner never does. The canary transcript is never written anywhere: only its error counts and whether the
//! marker word was heard. A speed gate without a timing for every run is `NO DATA` and exits non-zero.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::too_many_lines
)]

use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write as _},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use regia_spike_vox01::{
    Segment, Transcript, check_wav_format, normalize, parse_vosk_lines, parse_whisper_json,
    sha256_hex, vosk_decode_ms, wav_duration_ms, whisper_inference_ms, word_errors,
};
use serde_json::json;

const MEMORY: &str = "3g";
const CPUS: &str = "2";

fn arg(name: &str) -> Option<String> {
    let a: Vec<String> = std::env::args().collect();
    a.iter()
        .position(|x| x == name)
        .and_then(|i| a.get(i + 1))
        .cloned()
}

struct Run {
    stdout: String,
    stderr: String,
    wall_ms: f64,
    peak_mib: f64,
    code: i32,
}

/// `docker run` with the frozen isolation flags; `extra` is everything after the image-independent flags.
fn docker(
    name: &str,
    mounts: &[(&Path, &str)],
    tail: &[String],
) -> Result<(Vec<String>, Run), String> {
    let mut a: Vec<String> = [
        "run",
        "--rm",
        "--network",
        "none",
        "--memory",
        MEMORY,
        "--cpus",
        CPUS,
    ]
    .map(String::from)
    .into();
    a.extend([
        "--name".into(),
        name.into(),
        "--read-only".into(),
        "--tmpfs".into(),
        "/tmp".into(),
    ]);
    for (host, target) in mounts {
        a.extend(["-v".into(), format!("{}:{target}:ro", host.display())]);
    }
    a.extend(tail.iter().cloned());
    let start = Instant::now();
    let mut child = Command::new("docker")
        .args(&a)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start docker: {e}"))?;
    let read = |mut p: Box<dyn Read + Send>| {
        thread::spawn(move || {
            let mut s = String::new();
            let _ = p.read_to_string(&mut s);
            s
        })
    };
    let out = read(Box::new(child.stdout.take().unwrap()));
    let err = read(Box::new(child.stderr.take().unwrap()));
    let mut peak = 0.0_f64;
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
            break s;
        }
        // Sampled, so a short spike can be missed: reported as such in the results.
        if let Ok(o) = Command::new("docker")
            .args(["stats", "--no-stream", "--format", "{{.MemUsage}}", name])
            .output()
        {
            peak = peak.max(mem_mib(&String::from_utf8_lossy(&o.stdout)));
        }
        thread::sleep(Duration::from_millis(100));
    };
    let run = Run {
        stdout: out.join().unwrap_or_default(),
        stderr: err.join().unwrap_or_default(),
        wall_ms: start.elapsed().as_secs_f64() * 1000.0,
        peak_mib: peak,
        code: status.code().unwrap_or(-1),
    };
    Ok((a, run))
}

fn mem_mib(s: &str) -> f64 {
    let used = s.split('/').next().unwrap_or("").trim();
    let n: f64 = used
        .trim_end_matches(|c: char| c.is_alphabetic())
        .parse()
        .unwrap_or(0.0);
    match used.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.') {
        "GiB" => n * 1024.0,
        "KiB" => n / 1024.0,
        "B" => n / 1_048_576.0,
        _ => n,
    }
}

fn pct(v: &[f64], p: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    s.get((((s.len().max(1) - 1) as f64) * p).round() as usize)
        .copied()
        .unwrap_or(0.0)
}

fn main() -> Result<(), String> {
    let runtime = arg("--runtime").ok_or("--runtime whisper:base|whisper:small|vosk:small")?;
    let cond = arg("--cond").unwrap_or_else(|| "clean".into());
    let reps: usize = arg("--reps")
        .map_or(Ok(3), |v| v.parse())
        .map_err(|e| format!("--reps: {e}"))?;
    let limit: usize = arg("--limit")
        .map_or(Ok(usize::MAX), |v| v.parse())
        .map_err(|e| format!("--limit: {e}"))?;
    let audio = PathBuf::from(arg("--audio-dir").unwrap_or_else(|| "target/vox01/audio".into()));
    let models = PathBuf::from(arg("--models-dir").unwrap_or_else(|| "target/vox01/models".into()));
    let scripts = arg("--scripts")
        .unwrap_or_else(|| "docs/experiments/vox-01/golden/scripts-v1.jsonl".into());
    let out_path = arg("--out");
    let tr_dir = arg("--transcripts-dir").map(PathBuf::from);
    let (kind, model) = runtime
        .split_once(':')
        .ok_or("runtime needs a model: whisper:base")?;
    let whisper_image = std::env::var("VOX_WHISPER_IMAGE")
        .unwrap_or_else(|_| {
        "ghcr.io/ggml-org/whisper.cpp@sha256:3035ceb84e41a5b80466faeb92fc154d3ed2325ccb6b17d1369bf5afbbe68597".into()
    });
    let vosk_image = std::env::var("VOX_VOSK_IMAGE").unwrap_or_else(|_| "regia-vox-vosk:1".into());
    // `--wav FILE --lang it|en` transcribes one file of your own (`scripts/in-docker.sh note`): no scoring.
    let wav = arg("--wav").map(PathBuf::from);
    let audio_dir = wav.as_ref().map_or_else(
        || audio.join(&cond),
        |w| match w.parent() {
            Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
            _ => PathBuf::from("."),
        },
    );
    let audio_abs = fs::canonicalize(audio_dir).map_err(|e| format!("audio dir: {e}"))?;
    let models_abs = fs::canonicalize(&models).map_err(|e| format!("models dir: {e}"))?;

    let rows: Vec<serde_json::Value> = if let Some(w) = &wav {
        let stem = w
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("--wav needs a file")?;
        // The id reaches a `sh -c` line below.
        if !stem
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        {
            return Err("--wav: rename the file to letters, digits, '.', '_' and '-'".to_owned());
        }
        let lang = arg("--lang").ok_or("--wav needs --lang it|en")?;
        // Reaches a `sh -c` line below, and Vosk would silently use English for anything else.
        if lang != "it" && lang != "en" {
            return Err("--lang must be it or en".to_owned());
        }
        vec![json!({"id": stem, "lang": lang, "category": "adhoc", "text": ""})]
    } else {
        fs::read_to_string(&scripts)
            .map_err(|e| e.to_string())?
            .lines()
            .take(limit)
            .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
            .collect::<Result<_, _>>()?
    };
    let reps = if wav.is_some() { 1 } else { reps };
    let mut raw = out_path
        .as_ref()
        .map(|p| fs::File::create(p).map_err(|e| e.to_string()))
        .transpose()?;
    let mut emit = |v: serde_json::Value| {
        if let Some(f) = raw.as_mut() {
            let _ = writeln!(f, "{v}");
        }
    };

    // (lang) -> samples for the scoreboard
    let mut errs: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut by_category: BTreeMap<(String, String), (usize, usize)> = BTreeMap::new();
    let (mut rtf, mut wall, mut ram, mut crashes, mut runs) = (vec![], vec![], 0.0_f64, 0, 0);
    let mut command_logged = false;
    for (n, row) in rows.iter().enumerate() {
        let field = |k: &str| {
            row[k]
                .as_str()
                .ok_or_else(|| format!("scripts line {}: missing `{k}`", n + 1))
        };
        let (id, lang, cat, text) = (
            field("id")?,
            field("lang")?,
            field("category")?,
            field("text")?,
        );
        let wav_path = audio_abs.join(format!("{id}.wav"));
        let bytes = fs::read(&wav_path).map_err(|e| format!("{id}.wav: {e}"))?;
        check_wav_format(&bytes).map_err(|e| format!("{id}.wav: {e}"))?;
        let audio_ms = wav_duration_ms(&bytes)?;
        let reference = normalize(text, lang);
        for rep in 0..reps {
            let name = format!("vox-{}-{id}-{rep}", std::process::id());
            let in_audio = format!("/audio/{id}.wav");
            let (args, run, segs, inference) = if kind == "whisper" {
                let sh = format!(
                    "whisper-cli -t {CPUS} -m /models/ggml-{model}.bin -l {lang} -f {in_audio} -oj -of /tmp/o >&2 && cat /tmp/o.json"
                );
                let tail = [
                    "--entrypoint".into(),
                    "sh".into(),
                    whisper_image.clone(),
                    "-c".into(),
                    sh,
                ];
                let (a, r) = docker(
                    &name,
                    &[(&audio_abs, "/audio"), (&models_abs, "/models")],
                    &tail,
                )?;
                let segs = if r.code == 0 {
                    parse_whisper_json(&r.stdout)
                } else {
                    Err("exit".into())
                };
                let inf = whisper_inference_ms(&r.stderr);
                (a, r, segs, inf)
            } else {
                let dir = if lang == "it" {
                    "vosk-model-small-it-0.22"
                } else {
                    "vosk-model-small-en-us-0.15"
                };
                let tail = [vosk_image.clone(), format!("/models/{dir}"), in_audio];
                let (a, r) = docker(
                    &name,
                    &[(&audio_abs, "/audio"), (&models_abs, "/models")],
                    &tail,
                )?;
                let segs = if r.code == 0 {
                    parse_vosk_lines(&r.stdout)
                } else {
                    Err("exit".into())
                };
                let inf = vosk_decode_ms(&r.stderr);
                (a, r, segs, inf)
            };
            if !command_logged {
                emit(
                    json!({"header": true, "runtime": runtime, "cond": cond, "command": args.join(" "), "reps": reps}),
                );
                command_logged = true;
            }
            runs += 1;
            let Ok(segs) = segs else {
                crashes += 1;
                emit(json!({"id": id, "rep": rep, "status": "crash", "exit": run.code}));
                continue;
            };
            let hyp_text = segs
                .iter()
                .map(|s: &Segment| s.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            let heard = normalize(&hyp_text, lang);
            let marker = heard.iter().any(|w| w == "canary");
            if wav.is_some() {
                if marker {
                    return Err("refused: canary marker heard, nothing written".to_owned());
                }
                println!("transcript: {hyp_text}");
            }
            let (e, n) = word_errors(&reference, &heard);
            let acc = errs.entry(lang.to_owned()).or_default();
            acc.0 += e;
            acc.1 += n;
            let acc = by_category
                .entry((lang.to_owned(), cat.to_owned()))
                .or_default();
            acc.0 += e;
            acc.1 += n;
            if let Some(ms) = inference {
                rtf.push(ms / audio_ms.max(1) as f64);
            }
            wall.push(run.wall_ms / 1000.0);
            ram = ram.max(run.peak_mib);
            emit(
                json!({"id": id, "lang": lang, "category": cat, "rep": rep, "status": "ok", "errors": e,
                "ref_words": n, "audio_ms": audio_ms, "wall_ms": run.wall_ms, "inference_ms": inference,
                "peak_mib": run.peak_mib, "marker_heard": (cat == "canary").then_some(marker)}),
            );
            // The canary is scored but its transcript is never stored.
            if rep == reps - 1
                && cat != "canary"
                && let Some(dir) = &tr_dir
            {
                fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                let t = Transcript {
                    audio_sha256: sha256_hex(&bytes),
                    runtime: runtime.clone(),
                    lang: lang.into(),
                    segments: segs,
                };
                fs::write(
                    dir.join(format!("{id}.json")),
                    serde_json::to_string_pretty(&t).unwrap(),
                )
                .map_err(|e| e.to_string())?;
            }
        }
    }
    if wav.is_some() {
        return if crashes == 0 {
            Ok(())
        } else {
            Err("transcription failed".into())
        };
    }
    println!("runtime {runtime}  condition {cond}  runs {runs}  crashes {crashes}");
    for (lang, (e, n)) in &errs {
        println!(
            "  {lang}: micro WER {:.1}% ({e}/{n} words)",
            100.0 * *e as f64 / (*n).max(1) as f64
        );
    }
    for ((lang, cat), (e, n)) in &by_category {
        println!(
            "  {lang}/{cat}: WER {:.1}% ({e}/{n} words)",
            100.0 * *e as f64 / (*n).max(1) as f64
        );
    }
    let median_rtf = pct(&rtf, 0.5);
    let timed_all = runs > 0 && rtf.len() == runs;
    println!(
        "  inference RTF median {median_rtf:.3} p95 {:.3}  [gate: median <= 1.0 -> {}]",
        pct(&rtf, 0.95),
        match (timed_all, median_rtf <= 1.0) {
            (false, _) => "NO DATA",
            (true, true) => "ok",
            (true, false) => "TOO SLOW",
        }
    );
    println!(
        "  cold wall time p50 {:.1}s p95 {:.1}s  peak RAM (sampled) {ram:.0} MiB",
        pct(&wall, 0.5),
        pct(&wall, 0.95)
    );
    if !timed_all {
        return Err(format!(
            "{} of {runs} runs have no timing",
            runs - rtf.len()
        ));
    }
    Ok(())
}
