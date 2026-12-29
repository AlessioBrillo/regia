//! What a photographed sheet is about (`sheet-1`): its title, the tallest line, and the lines that say when. The rest of
//! the page would become a dozen notes; the person can still ask for all of it.

use time::OffsetDateTime;

use crate::{message::says, normalise::normalise};

/// Lines with a day or a time taken at most: a page with more is a timetable, and the person chooses.
const DATED: usize = 2;

/// The title and the dates of a page read as `lines`, each with its height; None when no line says when.
#[must_use]
pub fn gist(lines: &[(String, u32)], now: OffsetDateTime) -> Option<String> {
    let lines: Vec<(&str, u32)> = lines
        .iter()
        .map(|(text, height)| (text.trim(), *height))
        .filter(|(text, _)| text.chars().filter(|c| c.is_alphabetic()).count() > 2)
        .collect();
    let when = |text: &str| {
        let (day, time) = says(&normalise(text), now);
        day || time
    };
    let dated: Vec<&str> = lines
        .iter()
        .map(|(text, _)| *text)
        .filter(|text| when(text))
        .take(DATED)
        .collect();
    if dated.is_empty() {
        return None;
    }
    let tallest = lines.iter().map(|(_, height)| *height).max()?;
    // A long title takes two lines of about the same height.
    let title = lines
        .iter()
        .skip_while(|(_, height)| *height < tallest * 4 / 5)
        .take_while(|(_, height)| *height >= tallest * 4 / 5)
        .take(2)
        .map(|(text, _)| *text)
        .filter(|text| !dated.contains(text));
    // Punctuation at the end of a word would cut the title off its date, and so would a comma between the two.
    let title: Vec<&str> = title
        .flat_map(str::split_whitespace)
        .map(|w| w.trim_end_matches([',', '.', ';', '!', '?', ':']))
        .filter(|w| !w.is_empty())
        .collect();
    let dated = dated.join(", ");
    Some(if title.is_empty() {
        dated
    } else {
        format!("{}: {dated}", title.join(" "))
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn read(lines: &[(&str, u32)]) -> Option<String> {
        let now = OffsetDateTime::from_unix_timestamp(1_765_350_000).unwrap();
        let lines: Vec<(String, u32)> = lines.iter().map(|(t, h)| ((*t).to_owned(), *h)).collect();
        gist(&lines, now)
    }

    #[test]
    fn a_notice_gives_its_title_and_its_date() {
        let page = [
            ("Istituto Comprensivo Alba", 34),
            ("Uscita didattica al museo", 58),
            ("giovedì 18 dicembre alle ore 8:15", 42),
            (
                "Ritrovo davanti alla scuola. Portare il pranzo al sacco.",
                32,
            ),
            ("—", 90),
        ];
        assert_eq!(
            read(&page).unwrap(),
            "Uscita didattica al museo: giovedì 18 dicembre alle ore 8:15"
        );
    }

    #[test]
    fn a_title_and_its_date_are_read_as_one_thing() {
        for title in ["Festa di primavera", "Vieni alla festa!"] {
            let text = read(&[(title, 60), ("sabato 17 gennaio alle ore 15:30", 40)]).unwrap();
            let now = OffsetDateTime::from_unix_timestamp(1_765_350_000).unwrap();
            let parts = crate::parts::split_parts(&text, &[], now);
            assert_eq!(parts.len(), 1, "{parts:?}");
        }
    }

    #[test]
    fn a_long_title_keeps_both_lines_and_a_title_with_the_date_is_not_repeated() {
        let page = [
            ("Festa di fine anno", 60),
            ("della scuola", 55),
            ("sabato 20 dicembre", 40),
        ];
        assert_eq!(
            read(&page).unwrap(),
            "Festa di fine anno della scuola: sabato 20 dicembre"
        );
        let page = [("Cena sabato alle 20", 60), ("Pizzeria Da Gino", 30)];
        assert_eq!(read(&page).unwrap(), "Cena sabato alle 20");
        assert_eq!(read(&[("Ingresso libero", 60)]), None);
    }
}
