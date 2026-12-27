//! Whether a note is an appointment, something that happens at a time, or a thing to do by then (`appt-1`). It decides
//! what is proposed: an appointment is announced an hour before and has a place in the agenda. A tap changes it.
//! `shortcut:` closed word lists for Italian and English notes; a model replaces them where it reads better (ADR-009).

use time::OffsetDateTime;

use crate::{due::Due, list::propose_items, message, normalise::normalise, parts::is_verb};

/// What happens at a time, said by its name.
const HAPPENS: [&str; 56] = [
    "appuntamento",
    "visita",
    "controllo",
    "cena",
    "pranzo",
    "colazione",
    "aperitivo",
    "riunione",
    "colloquio",
    "incontro",
    "compleanno",
    "festa",
    "partita",
    "lezione",
    "corso",
    "allenamento",
    "palestra",
    "piscina",
    "concerto",
    "spettacolo",
    "cinema",
    "teatro",
    "matrimonio",
    "battesimo",
    "comunione",
    "cresima",
    "saggio",
    "recita",
    "gita",
    "esame",
    "volo",
    "treno",
    "dentista",
    "pediatra",
    "dottore",
    "medico",
    "parrucchiere",
    "fisioterapia",
    "catechismo",
    "assemblea",
    "ricevimento",
    "vacanza",
    "appointment",
    "visit",
    "dinner",
    "lunch",
    "breakfast",
    "meeting",
    "birthday",
    "party",
    "match",
    "lesson",
    "wedding",
    "concert",
    "flight",
    "interview",
];
/// Going there is still an appointment ("andiamo a cena da Anna"); any other verb first is a thing to do ("chiamare il
/// dentista", "prenotare la visita").
const GOING: [&str; 14] = [
    "andare", "andiamo", "vado", "abbiamo", "ho", "vediamo", "vedersi", "vederci", "esserci",
    "siamo", "go", "going", "have", "we",
];
/// Things to do that no ending gives away.
const TO_DO: [&str; 8] = [
    "compra", "buy", "call", "book", "pay", "prepare", "bring", "remind",
];
/// Words that make it everyone's.
const EVERYONE: [&str; 9] = [
    "tutti", "noi", "andiamo", "abbiamo", "insieme", "famiglia", "we", "us", "everyone",
];

/// An appointment as the rules read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Read {
    /// When it ends, if the note says so.
    pub ends: Option<OffsetDateTime>,
    /// The note speaks of everyone.
    pub everyone: bool,
}

/// Reads `text` as an appointment, or None when it is a thing to do or has no date. `due` is what was read of when.
#[must_use]
pub fn propose(text: &str, due: &Due, now: OffsetDateTime) -> Option<Read> {
    if *due == Due::Nothing {
        return None;
    }
    let text = normalise(text);
    let ends = match due {
        Due::At { at, .. } => message::end(&text, now, *at),
        _ => None,
    };
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let any = |list: &[&str]| words.iter().any(|w| list.contains(w));
    let to_do = propose_items(&text).is_some()
        || any(&TO_DO)
        || words
            .iter()
            .any(|w| is_verb(w) && !GOING.contains(w) && !HAPPENS.contains(w));
    (ends.is_some() || any(&HAPPENS) && !to_do).then(|| Read {
        ends,
        everyone: any(&EVERYONE),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use time::UtcOffset;

    use super::*;
    use crate::due::propose_due;

    fn read(text: &str) -> Option<Read> {
        // A Wednesday evening.
        let now = OffsetDateTime::from_unix_timestamp(1_765_350_000)
            .unwrap()
            .to_offset(UtcOffset::from_hms(1, 0, 0).unwrap());
        propose(text, &propose_due(text, now), now)
    }

    #[test]
    fn what_happens_is_told_from_what_is_to_do() {
        for text in [
            "Dentista domani alle 10",
            "Visita di controllo giovedì alle 9:30",
            "Sabato andiamo a cena da Anna alle 20",
            "Domani ho il colloquio a scuola alle 17",
            "Dinner at Anna's tomorrow at 20:00",
            "Compleanno di Luca il 20 dicembre",
            "L'idraulico viene domani dalle 9 alle 11",
        ] {
            assert!(read(text).is_some(), "{text}");
        }
        for text in [
            "Chiamare il dentista domani alle 10",
            "Domani alle 10 prenotare la visita",
            "Ricordami di pagare la gita entro venerdì",
            "Compra il regalo per la festa entro sabato",
            "Portare fuori la carta lunedì alle 9",
            "Marco ritira il pacco venerdì",
            "Dentista",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn a_range_says_when_it_ends() {
        let ends = |text: &str| read(text).unwrap().ends.map(|t| (t.hour(), t.minute()));
        assert_eq!(ends("Festa sabato dalle 16 alle 19"), Some((19, 0)));
        assert_eq!(
            ends("Riunione domani alle 17 fino alle 18:30"),
            Some((18, 30))
        );
        assert_eq!(ends("Corso domani dalle 11 alle 1"), Some((13, 0)));
        assert_eq!(ends("Dentista domani alle 10"), None);
        // Nothing sensible: the start stays, the end is left out.
        assert_eq!(ends("Riunione domani dalle 21 alle 20"), None);
    }

    #[test]
    fn everyone_is_said() {
        assert!(
            read("Sabato andiamo a cena da Anna alle 20")
                .unwrap()
                .everyone
        );
        assert!(!read("Dentista domani alle 10").unwrap().everyone);
    }
}
