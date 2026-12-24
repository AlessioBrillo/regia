//! Scores the rules or one model on `messages-v1` with the prompt `m1`.
//!
//! `cargo run -p regia-spike-ai01 --release --example messages -- rules | r3:<ollama model> | r4:<cloud model>`
//! `OLLAMA_URL` for `r3`; `MISTRAL_API_KEY` and `MISTRAL_URL` (any chat-completions provider) for `r4`. One call for
//! each message, temperature 0. Of the held half only the totals are printed.

use std::time::Instant;

use regia_spike_ai01::{
    llm,
    messages::{Reader, cases, passes, wrong_time},
    r3::Ollama,
    r4::Mistral,
};

fn main() -> Result<(), String> {
    let spec = std::env::args().nth(1).unwrap_or_default();
    let reader = match spec.split_once(':') {
        None if spec == "rules" => Reader::Rules,
        Some(("r3", model)) => {
            let url =
                std::env::var("OLLAMA_URL").unwrap_or_else(|_| "http://localhost:11434".into());
            Reader::Local(Ollama::new(&url, model)?)
        }
        Some(("r4", model)) => Reader::Cloud(Mistral::new(model)?),
        _ => return Err("rules | r3:<ollama model> | r4:<cloud model>".into()),
    };
    println!("{}", reader.version());
    let cases = cases()?;
    let mut ms = Vec::new();
    for set in ["tune", "held"] {
        let (mut pass, mut wrong, mut refused, mut total) = (0, 0, 0, 0);
        for c in cases.iter().filter(|c| c.set == set) {
            total += 1;
            let start = Instant::now();
            let got = reader.read(&c.input, c.now()?);
            ms.push(start.elapsed().as_millis());
            match &got {
                Ok(got) => {
                    let ok = passes(got, &c.parts);
                    let bad = wrong_time(got, &c.parts);
                    pass += u32::from(ok);
                    wrong += u32::from(bad);
                    if set == "tune" && !ok {
                        println!("{} {}", c.id, if bad { "WRONG" } else { "miss" });
                    }
                }
                Err(why) => {
                    // A dead provider is not a bad model: stop instead of scoring it.
                    if total == 1 && set == "tune" {
                        return Err(why.clone());
                    }
                    refused += 1;
                    if set == "tune" {
                        println!("{} refused: {why}", c.id);
                    }
                }
            }
        }
        println!("{set}: {pass}/{total} pass, {wrong} confident wrong times, {refused} refused");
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
