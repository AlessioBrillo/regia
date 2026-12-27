//! Questions about one's own notes, answered on the phone with the notes themselves (ADR-011): the rules read what is
//! asked ([`regia_assist::ask`]), the store finds it. Nothing is written and nothing leaves the phone.

use regia_assist::ask::{Question, What, Whose, read};
use regia_domain::{Repeat, RepeatUnit, Task, TaskStatus};
use time::{Date, Duration, OffsetDateTime, PrimitiveDateTime};

use crate::{App, AppError, Note, Op, store::Tx};

/// Notes shown for one question: more are not an answer.
const MOST: usize = 50;

/// One note that answers a question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The note.
    pub note: Note,
    /// When it was done or bought, for what is closed; the turn asked about, on the clock on the wall, for the rest.
    pub at: Option<PrimitiveDateTime>,
}

/// The answer to a question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// How the question was read, for the person to see.
    pub question: Question,
    /// The member it asks about, by name.
    pub member: Option<String>,
    /// The notes, the next to come first.
    pub found: Vec<Found>,
    /// Nothing answered the question as read: these only have its words.
    pub loose: bool,
}

impl App {
    /// Answers `text` with notes of this phone.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn ask(&self, text: &str, now: OffsetDateTime) -> Result<Answer, AppError> {
        let names: Vec<String> = self
            .family()?
            .map(|f| f.members)
            .unwrap_or_default()
            .into_iter()
            .filter(|m| !m.me)
            .map(|m| m.name)
            .collect();
        let question = read(text, &names, now);
        let tx = self.store.read()?;
        let mut found = answer(&tx, &question, &names, now)?;
        let mut loose = false;
        if found.is_empty() && !question.words.is_empty() {
            found = with_words(&tx, &question.words)?;
            loose = !found.is_empty();
        }
        let now = wall(now);
        // The next to come first, then the latest past, then what has no time.
        found.sort_by_key(|f| match f.at {
            Some(at) if at >= now => (0, at - now),
            Some(at) => (1, now - at),
            None => (2, Duration::ZERO),
        });
        found.truncate(MOST);
        let member = match question.whose {
            Whose::Member(i) => names.get(i).cloned(),
            _ => None,
        };
        Ok(Answer {
            question,
            member,
            found,
            loose,
        })
    }
}

fn answer(
    tx: &Tx<'_>,
    q: &Question,
    names: &[String],
    now: OffsetDateTime,
) -> Result<Vec<Found>, AppError> {
    let closed = match q.what {
        What::Done => Some(Op::Complete),
        What::Bought => Some(Op::Bought),
        _ => None,
    };
    let item = matches!(q.what, What::ToBuy | What::Bought);
    let tasks = if !q.words.is_empty() {
        tx.search(&q.words)?
    } else if let Some(op) = closed {
        // The offset of now is right for the day asked about but for an hour across a clock change.
        let unix = |t: PrimitiveDateTime| t.assume_offset(now.offset()).unix_timestamp();
        let (from, to) = q
            .range
            .map_or((i64::MIN, i64::MAX), |(a, b)| (unix(a), unix(b)));
        let done = tx.closed(op, from, to, MOST)?;
        done.into_iter().map(|(t, _)| t).collect()
    } else {
        tx.tasks("status = 'open' AND item = ?1", &[&item])?
    };
    let status = if closed.is_some() {
        TaskStatus::Done
    } else {
        TaskStatus::Open
    };
    let spesa = tx.spesa()?;
    let tasks: Vec<Task> = tasks
        .into_iter()
        .filter(|t| t.status == status && crate::is_item(t, spesa) == item)
        .collect();
    let mut found = Vec::new();
    for (note, task) in App::notes_of(tx, &tasks)?.into_iter().zip(&tasks) {
        let concerns = match q.whose {
            Whose::Anyone => true,
            Whose::Mine => note.mine,
            Whose::Member(i) => !note.mine && note.assigned_to.as_ref() == names.get(i),
        };
        if !concerns {
            continue;
        }
        if let Some(op) = closed {
            let at = tx
                .audit_of(task.header.id)?
                .iter()
                .rfind(|a| a.policy_version().as_str() == op.policy_version())
                .map(|a| wall(a.at().0));
            if q.range
                .is_none_or(|(from, to)| at.is_some_and(|at| from <= at && at < to))
            {
                found.push(Found { note, at });
            }
            continue;
        }
        let due = note.due.map(wall);
        let past = due.is_some_and(|d| d < wall(now));
        let late = past && note.appointment.is_none() && note.repeat.is_none();
        let at = match (q.what, q.range) {
            (What::Late, _) if !late => continue,
            (What::Undated, _) if due.is_some() => continue,
            (What::Appointments, _) if note.appointment.is_none() => continue,
            (What::Late | What::Undated | What::ToBuy, _) => due,
            (_, Some((from, to))) => match turn(&note, from) {
                Some(at) if at < to => Some(at),
                _ if q.today && late => due,
                _ => continue,
            },
            // "impegni" alone, or "quando ho il dentista?": the next time, or the last one when words ask for it.
            (_, None) => match turn(&note, wall(now)) {
                Some(at) => Some(at),
                None if q.words.is_empty() && note.appointment.is_some() => continue,
                None => due,
            },
        };
        found.push(Found { note, at });
    }
    Ok(found)
}

/// Every note, open or done, that has all of `words`.
fn with_words(tx: &Tx<'_>, words: &[String]) -> Result<Vec<Found>, AppError> {
    let tasks: Vec<Task> = tx
        .search(words)?
        .into_iter()
        .filter(|t| t.status != TaskStatus::Cancelled)
        .collect();
    let notes = App::notes_of(tx, &tasks)?;
    let mut found = Vec::new();
    for note in notes {
        let at = if note.status == TaskStatus::Done {
            let id = note.id.parse().map_err(|_| AppError::NotFound)?;
            tx.audit_of(id)?.last().map(|a| wall(a.at().0))
        } else {
            note.due.map(wall)
        };
        found.push(Found { note, at });
    }
    Ok(found)
}

/// The clock on the wall where `t` was written.
fn wall(t: OffsetDateTime) -> PrimitiveDateTime {
    PrimitiveDateTime::new(t.date(), t.time())
}

/// The first time of an open note at or after `from`: its date, or a later turn when it repeats.
fn turn(note: &Note, from: PrimitiveDateTime) -> Option<PrimitiveDateTime> {
    let due = wall(note.due?);
    if due >= from {
        return Some(due);
    }
    let r = note.repeat?;
    // Counted from the first time, like the app does: a short month does not shift the later turns.
    (0..10_000).map_while(|k| nth(r, k)).find(|t| *t >= from)
}

fn nth(r: Repeat, k: i32) -> Option<PrimitiveDateTime> {
    let first = wall(r.from.0);
    let n = k.checked_mul(i32::from(r.every.get()))?;
    let months = match r.unit {
        RepeatUnit::Day => return first.checked_add(Duration::days(n.into())),
        RepeatUnit::Week => return first.checked_add(Duration::weeks(n.into())),
        RepeatUnit::Month => n,
        RepeatUnit::Year => n.checked_mul(12)?,
    };
    let month = i32::from(u8::from(first.month())) - 1 + months;
    let (year, month) = (first.year() + month.div_euclid(12), month.rem_euclid(12));
    let month = time::Month::try_from(u8::try_from(month + 1).ok()?).ok()?;
    let day = first.day().min(month.length(year));
    let date = Date::from_calendar_date(year, month, day).ok()?;
    Some(PrimitiveDateTime::new(date, first.time()))
}
