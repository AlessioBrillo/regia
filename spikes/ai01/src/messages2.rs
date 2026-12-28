//! The message set `messages-v2` (rules in `docs/experiments/ai-01/rules-messages-v2.md`): a model copies the words that
//! say when, and the rules of the app compute the date.

use std::sync::LazyLock;

use regia_assist::{
    appointment,
    due::{Chosen, Due, propose_due, propose_repeat},
    list::propose_items,
    parts::split_parts,
};
use serde::Deserialize;
use serde_json::json;
use time::OffsetDateTime;

use crate::{
    llm,
    messages::{Part as Dated, passes as dated_passes, wrong_time as dated_wrong},
    r3::Ollama,
    r4::Mistral,
};

const SET: &str = include_str!("../../../docs/experiments/ai-01/golden/messages-v2.jsonl");
const PROMPT_DOC: &str = include_str!("../../../docs/experiments/ai-01/prompt-messages-v2.md");
/// Prompt version recorded with every run.
pub const PROMPT_VERSION: &str = "m2";
static PROMPT: LazyLock<String> = LazyLock::new(|| llm::extract_system_prompt(PROMPT_DOC));
/// The members the set speaks of.
const NAMES: [&str; 3] = ["Mamma", "Luca", "Anna"];

/// One line of the set.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    /// `N-Tnn` or `N-Hnn`.
    pub id: String,
    /// `tune` or `held`.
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
        OffsetDateTime::parse(&self.now, &time::format_description::well_known::Rfc3339)
            .map_err(|e| e.to_string())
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
    /// What the app chose: `day` or `month`.
    pub chosen: Option<String>,
    /// The person has to say it.
    pub ask: bool,
    /// What goes to the shopping list.
    pub items: Vec<String>,
    /// An appointment.
    pub event: bool,
    /// The member it is for.
    pub who: Option<String>,
}

impl Part {
    fn dated(&self) -> Dated {
        Dated {
            day: self.day.clone(),
            time: self.time.clone(),
            chosen: self.chosen.clone(),
            ask: self.ask,
            items: self.items.iter().map(|i| i.to_lowercase()).collect(),
        }
    }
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
    /// A cloud model. The set is synthetic, so it may go there.
    Cloud(Mistral),
}

/// A model's answer. Dates are not in it: it cannot write one.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    parts: Vec<Copied>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Copied {
    text: String,
    when: Option<String>,
    kind: String,
    who: Option<String>,
    #[serde(default)]
    items: Vec<String>,
}

impl Reader {
    /// Reads one message.
    ///
    /// # Errors
    /// The model failed, or its answer was refused.
    pub fn read(&self, text: &str, now: OffsetDateTime) -> Result<Vec<Part>, String> {
        let messages = json!([
            {"role": "system", "content": *PROMPT},
            {"role": "user", "content": llm::user_text(text, now)},
        ]);
        match self {
            Self::Rules => Ok(rules(text, now)),
            Self::Local(m) => answer(&m.chat(&messages)?, text, now),
            Self::Cloud(m) => answer(&m.chat(&messages)?, text, now),
        }
    }
}

fn part(due: &Due) -> Part {
    let (day, time, ask, chosen) = match due {
        Due::At { at, chosen, .. } => (
            Some(at.date().to_string()),
            Some(format!("{:02}:{:02}", at.hour(), at.minute())),
            false,
            *chosen,
        ),
        Due::Day { day, chosen, .. } => (Some(day.to_string()), None, false, *chosen),
        Due::Ask { day, .. } => (day.map(|d| d.to_string()), None, true, None),
        Due::Nothing => (None, None, false, None),
    };
    let chosen = chosen.map(|c| match c {
        Chosen::Day => "day".to_owned(),
        Chosen::Month => "month".to_owned(),
    });
    Part {
        day,
        time,
        chosen,
        ask,
        ..Part::default()
    }
}

/// When `text` happens; for a repetition, its first time.
fn due(text: &str, now: OffsetDateTime) -> Due {
    propose_repeat(text, now).map_or_else(|| propose_due(text, now), |r| r.first)
}

fn rules(text: &str, now: OffsetDateTime) -> Vec<Part> {
    let names = NAMES.map(str::to_owned);
    let split = split_parts(text, &names, now);
    // One part: the app keeps the whole text.
    let whole = split.len() < 2;
    let member = |n: Option<&(usize, String)>| n.map(|(i, _)| names[*i].clone());
    if split.is_empty() {
        return vec![Part::default()];
    }
    split
        .iter()
        .map(|p| {
            let t = if whole { text } else { &p.text };
            let due = due(t, now);
            Part {
                event: appointment::propose(t, &due, now).is_some(),
                who: member(p.assignee.as_ref()),
                items: propose_items(t).map(|i| i.items).unwrap_or_default(),
                ..part(&due)
            }
        })
        .collect()
}

/// Checks a model's answer against the message and computes the dates from the words it copied.
///
/// # Errors
/// Not the agreed shape, or words that are not in the message.
pub fn answer(raw: &str, input: &str, now: OffsetDateTime) -> Result<Vec<Part>, String> {
    let reply: Reply =
        serde_json::from_str(llm::unfenced(raw)).map_err(|e| format!("unusable output: {e}"))?;
    if reply.parts.is_empty() {
        return Err("no parts".to_owned());
    }
    let copied = |s: &str| !s.trim().is_empty() && input.contains(s.trim());
    reply
        .parts
        .into_iter()
        .map(|p| {
            if !copied(&p.text) || p.when.as_deref().is_some_and(|w| !copied(w)) {
                return Err("words not in the message".to_owned());
            }
            if !matches!(p.kind.as_str(), "event" | "task" | "shopping") {
                return Err("unknown kind".to_owned());
            }
            // "cena alle 8": what makes it the evening may be outside the words copied.
            let due = match (p.when.as_deref().map(|w| due(w, now)), due(&p.text, now)) {
                (None, _) => Due::Nothing,
                (Some(Due::Ask { .. }), sure @ Due::At { .. }) | (Some(Due::Nothing), sure) => sure,
                (
                    Some(Due::At { at: words, .. }),
                    Due::At {
                        at,
                        chosen,
                        evidence,
                    },
                ) if at - words == time::Duration::hours(12) => Due::At {
                    at,
                    chosen,
                    evidence,
                },
                (Some(read), _) => read,
            };
            Ok(Part {
                event: p.kind == "event",
                who: p.who.filter(|w| NAMES.contains(&w.as_str())),
                items: p.items,
                ..part(&due)
            })
        })
        .collect()
}

/// Whether day, time, what was chosen or asked and the items are what the message says.
#[must_use]
pub fn passes(got: &[Part], want: &[Part]) -> bool {
    let dated = |p: &[Part]| p.iter().map(Part::dated).collect::<Vec<_>>();
    dated_passes(&dated(got), &dated(want))
}

/// A date and time put forward without a doubt that no part of the message says.
#[must_use]
pub fn wrong_time(got: &[Part], want: &[Part]) -> bool {
    let dated = |p: &[Part]| p.iter().map(Part::dated).collect::<Vec<_>>();
    dated_wrong(&dated(got), &dated(want))
}
