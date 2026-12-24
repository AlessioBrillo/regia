//! The message set `messages-v1` (rules in `docs/experiments/ai-01/rules-messages-v1.md`): one shape and one score for
//! the rules of the app and for a model.

use std::sync::LazyLock;

use regia_assist::{
    due::{Chosen, Due, PIPELINE, propose_due},
    list::{self, propose_items},
    parts::{self, split_parts},
};
use serde::Deserialize;
use serde_json::{Value, json};
use time::{
    Date, OffsetDateTime,
    format_description::well_known::{Iso8601, Rfc3339},
};

use crate::{due::hh_mm, llm, r3::Ollama, r4::Mistral};

const SET: &str = include_str!("../../../docs/experiments/ai-01/golden/messages-v1.jsonl");
const PROMPT_DOC: &str = include_str!("../../../docs/experiments/ai-01/prompt-messages-v1.md");
/// Prompt version recorded with every run.
pub const PROMPT_VERSION: &str = "m1";
static PROMPT: LazyLock<String> = LazyLock::new(|| llm::extract_system_prompt(PROMPT_DOC));

/// One line of the set.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    /// `M-Tnn` or `M-Hnn`.
    pub id: String,
    /// `tune` or `held`: of the second, only totals are ever shown.
    pub set: String,
    now: String,
    /// The message.
    pub input: String,
    /// What the app should show.
    pub parts: Vec<Part>,
}

impl Case {
    /// The instant the message is read at.
    ///
    /// # Errors
    /// `now` is not RFC 3339.
    pub fn now(&self) -> Result<OffsetDateTime, String> {
        OffsetDateTime::parse(&self.now, &Rfc3339).map_err(|e| e.to_string())
    }
}

/// What a part says, expected or read.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Part {
    /// ISO date.
    pub day: Option<String>,
    /// `HH:MM`.
    pub time: Option<String>,
    /// What the message leaves out and the app has to say it chose: `day` or `month`.
    pub chosen: Option<String>,
    /// The person has to say it.
    pub ask: bool,
    /// What goes to the shopping list.
    pub items: Vec<String>,
}

/// The set.
///
/// # Errors
/// A line is not a case.
pub fn cases() -> Result<Vec<Case>, String> {
    SET.lines()
        .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
        .collect()
}

/// Who reads the messages.
pub enum Reader {
    /// The rules of the app.
    Rules,
    /// A local model.
    Local(Ollama),
    /// A cloud model behind a chat-completions endpoint. The set is synthetic, so it may go there.
    Cloud(Mistral),
}

impl Reader {
    /// Exact rules or model, and prompt.
    #[must_use]
    pub fn version(&self) -> String {
        match self {
            Self::Rules => format!("{PIPELINE}, {}, {}", parts::RULES, list::RULES),
            Self::Local(m) => format!("{} {PROMPT_VERSION}", m.name()),
            Self::Cloud(m) => format!("{} {PROMPT_VERSION}", m.name()),
        }
    }

    /// Reads one message.
    ///
    /// # Errors
    /// The model failed, or its answer was refused: a miss, never a wrong time.
    pub fn read(&self, text: &str, now: OffsetDateTime) -> Result<Vec<Part>, String> {
        let messages = || {
            json!([
                {"role": "system", "content": *PROMPT},
                {"role": "user", "content": llm::user_text(text, now)},
            ])
        };
        match self {
            Self::Rules => Ok(rules(text, now)),
            Self::Local(m) => answer(&m.chat(&messages())?, text),
            Self::Cloud(m) => answer(&m.chat(&messages())?, text),
        }
    }
}

/// Reads a text as the app does: split first, then a date and a list for each part.
fn rules(text: &str, now: OffsetDateTime) -> Vec<Part> {
    let parts = split_parts(text, &[], now);
    // One part: the app keeps the whole text.
    let texts: Vec<&str> = match parts.len() {
        0 | 1 => vec![text],
        _ => parts.iter().map(|p| p.text.as_str()).collect(),
    };
    texts
        .into_iter()
        .map(|t| {
            let (day, time, ask, left_out) = match propose_due(t, now) {
                Due::At { at, chosen, .. } => (
                    Some(at.date().to_string()),
                    Some(format!("{:02}:{:02}", at.hour(), at.minute())),
                    false,
                    chosen,
                ),
                Due::Day { day, chosen, .. } => (Some(day.to_string()), None, false, chosen),
                Due::Ask { day, .. } => (day.map(|d| d.to_string()), None, true, None),
                Due::Nothing => (None, None, false, None),
            };
            Part {
                day,
                time,
                chosen: left_out.map(|c| {
                    match c {
                        Chosen::Day => "day",
                        Chosen::Month => "month",
                    }
                    .to_owned()
                }),
                ask,
                items: propose_items(t).map(|i| i.items).unwrap_or_default(),
            }
        })
        .collect()
}

/// Checks a model's answer against the message before anybody sees it.
///
/// # Errors
/// Not the agreed shape, a text that is not in the message, a day or time that does not exist.
pub fn answer(raw: &str, input: &str) -> Result<Vec<Part>, String> {
    let mut v: Value =
        serde_json::from_str(llm::unfenced(raw)).map_err(|e| format!("unusable output: {e}"))?;
    let parts = v["parts"].as_array_mut().ok_or("no parts")?;
    parts
        .iter_mut()
        .map(|p| {
            let text = p
                .as_object_mut()
                .and_then(|p| p.remove("text"))
                .ok_or("a part without its text")?;
            let text = text.as_str().map(str::trim).unwrap_or_default();
            if text.is_empty() || !input.contains(text) {
                return Err("text not in the message".to_owned());
            }
            let part: Part = serde_json::from_value(p.take()).map_err(|e| e.to_string())?;
            let day_ok = part
                .day
                .as_deref()
                .is_none_or(|d| d.len() == 10 && Date::parse(d, &Iso8601::DATE).is_ok());
            let time_ok = part
                .time
                .as_deref()
                .is_none_or(|t| t.len() == 5 && hh_mm(t).is_some());
            if day_ok && time_ok {
                Ok(part)
            } else {
                Err("a day or time that does not exist".to_owned())
            }
        })
        .collect()
}

/// Whether `got` is what the message says. A question passes when it is asked; a day it carries must be the right one.
#[must_use]
pub fn passes(got: &[Part], want: &[Part]) -> bool {
    got.len() == want.len()
        && got.iter().zip(want).all(|(g, w)| {
            if w.ask {
                g.ask && (g.day.is_none() || g.day == w.day)
            } else {
                g == w
            }
        })
}

/// A date and time put forward without a doubt that no part of the message says.
#[must_use]
pub fn wrong_time(got: &[Part], want: &[Part]) -> bool {
    got.iter().any(|g| {
        !g.ask
            && g.time.is_some()
            && !want
                .iter()
                .any(|w| !w.ask && w.day == g.day && w.time == g.time)
    })
}
