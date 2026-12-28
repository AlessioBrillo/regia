//! Scores the rules or one model on `messages-v2` with the prompt `m2`, or on `messages-v1` with `m1` when `V1` is set.
//!
//! `cargo run -p regia-spike-ai01 --release --example messages -- rules | r3:<ollama model> | r4:<cloud model>`
//! `OLLAMA_URL` for `r3`; `MISTRAL_API_KEY` and `MISTRAL_URL` (any chat-completions provider) for `r4`. One call for
//! each message, temperature 0. Of the held half only the totals are printed.

use std::time::Instant;

use regia_spike_ai01::{llm, messages, messages2, r3::Ollama, r4::Mistral};
use time::OffsetDateTime;

/// What one message gave: right, a confident wrong time, and how many parts had the right `event` and `who`.
#[allow(clippy::struct_excessive_bools)]
struct Score {
    ok: bool,
    wrong: bool,
    event: bool,
    who: bool,
}

type Row = (String, String, String, OffsetDateTime);
type Judge = Box<dyn Fn(usize, &str, OffsetDateTime) -> Result<Score, String>>;

fn local(model: &str) -> Result<Ollama, String> {
    let url = std::env::var("OLLAMA_URL").unwrap_or_else(|_| "http://localhost:11434".into());
    Ollama::new(&url, model)
}

fn first(spec: &str) -> Result<(Vec<Row>, Judge), String> {
    use messages::{Reader, cases, passes, wrong_time};
    let reader = match spec.split_once(':') {
        None if spec == "rules" => Reader::Rules,
        Some(("r3", model)) => Reader::Local(local(model)?),
        Some(("r4", model)) => Reader::Cloud(Mistral::new(model)?),
        _ => return Err("rules | r3:<ollama model> | r4:<cloud model>".into()),
    };
    println!("{}", reader.version());
    let cases = cases()?;
    let rows = cases
        .iter()
        .map(|c| Ok((c.id.clone(), c.set.clone(), c.input.clone(), c.now()?)))
        .collect::<Result<_, String>>()?;
    let judge = move |i: usize, text: &str, now| {
        let got = reader.read(text, now)?;
        Ok(Score {
            ok: passes(&got, &cases[i].parts),
            wrong: wrong_time(&got, &cases[i].parts),
            event: false,
            who: false,
        })
    };
    Ok((rows, Box::new(judge)))
}

fn second(spec: &str) -> Result<(Vec<Row>, Judge), String> {
    use messages2::{PROMPT_VERSION, Reader, cases, passes, wrong_time};
    let reader = match spec.split_once(':') {
        None if spec == "rules" => Reader::Rules,
        Some(("r3", model)) => Reader::Local(local(model)?),
        Some(("r4", model)) => Reader::Cloud(Mistral::new(model)?),
        _ => return Err("rules | r3:<ollama model> | r4:<cloud model>".into()),
    };
    println!("{spec} on messages-v2, prompt {PROMPT_VERSION}");
    let cases = cases()?;
    let rows = cases
        .iter()
        .map(|c| Ok((c.id.clone(), c.set.clone(), c.input.clone(), c.now()?)))
        .collect::<Result<_, String>>()?;
    let judge = move |i: usize, text: &str, now| {
        let (got, want) = (reader.read(text, now)?, &cases[i].parts);
        let same = |f: fn(&messages2::Part) -> (bool, Option<String>)| {
            got.len() == want.len() && got.iter().zip(want).all(|(g, w)| f(g) == f(w))
        };
        Ok(Score {
            ok: passes(&got, want),
            wrong: wrong_time(&got, want),
            event: same(|p| (p.event, None)),
            who: same(|p| (false, p.who.clone())),
        })
    };
    Ok((rows, Box::new(judge)))
}

fn main() -> Result<(), String> {
    let spec = std::env::args().nth(1).unwrap_or_default();
    let (rows, judge) = if std::env::var_os("V1").is_some() {
        first(&spec)?
    } else {
        second(&spec)?
    };
    let mut ms = Vec::new();
    for set in ["tune", "held"] {
        let (mut pass, mut wrong, mut refused, mut total) = (0, 0, 0, 0);
        let (mut event, mut who) = (0, 0);
        for (i, (id, _, input, now)) in rows.iter().enumerate().filter(|(_, r)| r.1 == set) {
            total += 1;
            let start = Instant::now();
            let got = judge(i, input, *now);
            ms.push(start.elapsed().as_millis());
            match got {
                Ok(s) => {
                    pass += u32::from(s.ok);
                    wrong += u32::from(s.wrong);
                    event += u32::from(s.event);
                    who += u32::from(s.who);
                    if set == "tune" && !s.ok {
                        println!("{id} {}", if s.wrong { "WRONG" } else { "miss" });
                    }
                }
                Err(why) => {
                    // A dead provider is not a bad model: stop instead of scoring it.
                    if total == 1 && set == "tune" {
                        return Err(why);
                    }
                    refused += 1;
                    if set == "tune" {
                        println!("{id} refused: {why}");
                    }
                }
            }
        }
        println!(
            "{set}: {pass}/{total} pass, {wrong} confident wrong times, {refused} refused; event {event}, who {who}"
        );
    }
    ms.sort_unstable();
    let (tokens_in, tokens_out) = llm::take_tokens();
    println!(
        "ms p50 {} p95 {}; tokens in {tokens_in} out {tokens_out}",
        ms[ms.len() / 2],
        ms[ms.len() * 95 / 100]
    );
    Ok(())
}
