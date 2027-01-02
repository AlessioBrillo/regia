//! Items to buy read in a note (`list-3`): a proposal for a person to confirm and edit, never a fact.
//!
//! A buy word ("comprare", "buy") or a shopping word ("spesa", "groceries") is the cue; what follows it is split on
//! commas and on "e" / "and". Date words are left to [`crate::due`] and dropped from the items.
//! `ponytail:` closed word lists for short Italian and English notes; "2 litri di latte" and "latte" are different
//! items. A model replaces this with AI-01 R3.

use crate::r0::is_weekday;

/// What the rules read as a shopping list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Items {
    /// The items, in the order they were said, without duplicates.
    pub items: Vec<String>,
    /// The cue word, verbatim from the note.
    pub evidence: String,
}

/// Version of these rules, shown next to the proposal.
pub const RULES: &str = "list-3";

const CUES: [&str; 11] = [
    "compra",
    "comprare",
    "comprate",
    "comprami",
    "spesa",
    "buy",
    "groceries",
    "grocery",
    "shopping",
    "acquistare",
    "acquista",
];
const SEPARATORS: [&str; 4] = ["e", "ed", "and", "&"];
/// With the weekdays of R0, what ends an item.
const DATE_WORDS: [&str; 15] = [
    "oggi",
    "domani",
    "domattina",
    "dopodomani",
    "stasera",
    "stamattina",
    "alle",
    "entro",
    "today",
    "tomorrow",
    "tonight",
    "before",
    "by",
    "ogni",
    "every",
];
/// What joins an item to its date ("il pane per venerdì"): dropped with the date.
const JOINING: [&str; 6] = ["per", "di", "del", "for", "on", "of"];
const LEADING: [&str; 21] = [
    "il", "lo", "la", "i", "gli", "le", "un", "uno", "una", "del", "dello", "della", "dei",
    "degli", "delle", "anche", "the", "a", "an", "some", "also",
];

/// The word a list starts after, when it is not one of [`CUES`]: what is wanted or missing, what is added to the
/// list, what to take at the supermarket. Each needs its neighbours, because alone these words say other things.
fn phrase(words: &[&str]) -> Option<usize> {
    let w: Vec<String> = words.iter().map(|w| bare(w)).collect();
    let at = |i: usize| w.get(i).map_or("", String::as_str);
    let before = |i: usize| i.checked_sub(1).map_or("", at);
    let article = |x: &str| {
        matches!(x, "il" | "lo" | "la" | "i" | "gli" | "le")
            || x.starts_with("l'")
            || x.starts_with("l’")
    };
    let at_the_shop =
        (1..w.len()).any(|i| matches!(at(i), "super" | "supermercato") && before(i) == "al");
    let adds = |i: usize| {
        w[..i]
            .iter()
            .any(|x| matches!(x.as_str(), "aggiungi" | "aggiungete" | "metti" | "mettete"))
    };
    (0..w.len()).find(|&i| match at(i) {
        // "servono i fogli", "mi servirebbero due litri"; not "la sala serve".
        "servono" | "servirebbero" => i == 0 || i == 1 && matches!(before(i), "mi" | "ci"),
        // "manca il latte"; not "manca poco", "mancano due giorni", "mi manca Anna".
        "manca" | "mancano" => (i == 0 || i == 1 && before(i) == "ci") && article(at(i + 1)),
        // "aggiungi alla lista"; not "alla lista degli invitati".
        "lista" => {
            matches!(before(i), "alla" | "in")
                && adds(i)
                && !matches!(
                    at(i + 1),
                    "di" | "del" | "dei" | "degli" | "delle" | "della"
                )
        }
        "prendi" | "prendete" => at_the_shop,
        _ => false,
    })
}

/// Reads `text` as a shopping list, or `None` when there is no cue or nothing after it.
#[must_use]
pub fn propose_items(text: &str) -> Option<Items> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let cue = words
        .iter()
        .position(|w| CUES.contains(&bare(w).as_str()))
        .or_else(|| phrase(&words))?;
    let items = read(&words[cue + 1..], true);
    (!items.is_empty()).then(|| Items {
        items,
        evidence: words[cue]
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_owned(),
    })
}

/// Reads what a person typed into the list's own box: no cue is needed (a leading one is skipped) and date words
/// stay, because "crema dopo sole" is an item and nobody reviews these before they are added.
#[must_use]
pub fn split(text: &str) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let cues = words
        .iter()
        .take_while(|w| CUES.contains(&bare(w).as_str()))
        .count();
    read(&words[cues..], false)
}

fn read(words: &[&str], dated: bool) -> Vec<String> {
    let mut items: Vec<String> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for w in words {
        let b = bare(w);
        if SEPARATORS.contains(&b.as_str()) {
            push(&mut items, &current, dated);
            current.clear();
            continue;
        }
        if !b.is_empty() {
            current.push(w);
        }
        if w.ends_with([',', ';', '.', ':']) {
            push(&mut items, &current, dated);
            current.clear();
        }
    }
    push(&mut items, &current, dated);
    items
}

/// The key two items share when they are the same thing: lowercase, single spaces, no leading article.
#[must_use]
pub fn item_key(item: &str) -> String {
    let mut words: Vec<String> = item.split_whitespace().map(str::to_lowercase).collect();
    while words.len() > 1 && LEADING.contains(&words[0].as_str()) {
        words.remove(0);
    }
    if let Some(first) = words.first_mut()
        && let Some(rest) = first
            .strip_prefix("l'")
            .or_else(|| first.strip_prefix("l’"))
        && !rest.is_empty()
    {
        *first = rest.to_owned();
    }
    words.join(" ")
}

/// Lowercase word without surrounding punctuation.
fn bare(w: &str) -> String {
    w.trim_matches(|c: char| !c.is_alphanumeric() && c != '&')
        .to_lowercase()
}

/// Adds one item without leading articles; when `dated`, date words and what follows them are dropped too.
fn push(items: &mut Vec<String>, words: &[&str], dated: bool) {
    let date = |w: &str| {
        let w = bare(w);
        dated && (DATE_WORDS.contains(&w.as_str()) || is_weekday(&w))
    };
    let joining = |w: &str| JOINING.contains(&bare(w).as_str());
    let mut ws: Vec<&str> = words
        .iter()
        .map(|w| w.trim_matches(|c: char| matches!(c, ',' | ';' | '.' | ':' | '!' | '?')))
        .filter(|w| !w.is_empty())
        .collect();
    while ws.first().is_some_and(|w| {
        date(w)
            || LEADING.contains(&bare(w).as_str())
            || joining(w) && ws.get(1).is_some_and(|next| date(next))
    }) {
        ws.remove(0);
    }
    if dated {
        // Where to buy and how it is asked are not part of the thing.
        let said = |ws: &[&str], at: usize, want: &[&str]| {
            ws.len() >= at + want.len()
                && want.iter().enumerate().all(|(i, x)| bare(ws[at + i]) == *x)
        };
        for tail in [
            &["per", "favore"][..],
            &["please"],
            &["al", "super"],
            &["al", "supermercato"],
        ] {
            if ws.len() > tail.len() && said(&ws, ws.len() - tail.len(), tail) {
                ws.truncate(ws.len() - tail.len());
            }
            if tail[0] == "al" && ws.len() > tail.len() && said(&ws, 0, tail) {
                ws.drain(..tail.len());
                while ws.len() > 1 && LEADING.contains(&bare(ws[0]).as_str()) {
                    ws.remove(0);
                }
            }
        }
    }
    if let Some(cut) = ws.iter().position(|w| date(w)) {
        ws.truncate(cut);
        while ws.len() > 1 && ws.last().is_some_and(|w| joining(w)) {
            ws.pop();
        }
    }
    let item = ws.join(" ");
    if item.is_empty() || items.iter().any(|i| item_key(i) == item_key(&item)) {
        return;
    }
    items.push(item);
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn items(text: &str) -> Vec<String> {
        propose_items(text).map(|i| i.items).unwrap_or_default()
    }

    #[test]
    fn a_dictated_list_is_split_on_commas_and_conjunctions() {
        let i = propose_items("Comprare latte, pane e uova").unwrap();
        assert_eq!(i.items, ["latte", "pane", "uova"]);
        assert_eq!(i.evidence, "Comprare");
        assert_eq!(
            items("lista della spesa: il latte; 2 litri di acqua and the bread."),
            ["latte", "2 litri di acqua", "bread"]
        );
    }

    #[test]
    fn date_words_are_left_out_of_items() {
        assert_eq!(
            items("comprare domani latte e pane alle 18"),
            ["latte", "pane"]
        );
        assert_eq!(items("buy milk tomorrow"), ["milk"]);
        assert_eq!(items("compra il pane venerdì"), ["pane"]);
        assert_eq!(items("compra il pane per venerdì"), ["pane"]);
        assert_eq!(items("compra il pane ogni lunedì"), ["pane"]);
        assert_eq!(items("buy milk on Friday"), ["milk"]);
        assert_eq!(
            items("Compra il regalo per Anna entro venerdì"),
            ["regalo per Anna"]
        );
        assert_eq!(items("compra per venerdì pane, uova"), ["pane", "uova"]);
        assert_eq!(
            items("compra latte e pane per Anna"),
            ["latte", "pane per Anna"]
        );
    }

    #[test]
    fn no_cue_or_nothing_after_it_is_not_a_list() {
        assert_eq!(
            propose_items("Chiamare il dentista domani alle dieci"),
            None
        );
        assert_eq!(propose_items("fare la spesa domani"), None);
        assert_eq!(propose_items("prendere il treno"), None);
        assert_eq!(propose_items(""), None);
    }

    #[test]
    fn what_is_typed_into_the_list_keeps_every_word() {
        assert_eq!(
            split("crema dopo sole, pane di ieri e latte"),
            ["crema dopo sole", "pane di ieri", "latte"]
        );
        assert_eq!(split("comprare il latte by Domani"), ["latte by Domani"]);
        assert!(split("  ").is_empty());
    }

    #[test]
    fn what_is_missing_or_wanted_is_a_list_too() {
        for (text, want) in [
            (
                "servono: pannolini, salviette e il latte in polvere",
                &["pannolini", "salviette", "latte in polvere"][..],
            ),
            (
                "Mi servirebbero due litri di latte e il burro",
                &["due litri di latte", "burro"],
            ),
            ("Manca il latte", &["latte"]),
            ("ci mancano le uova e l'olio", &["uova", "l'olio"]),
            (
                "Aggiungi alla lista detersivo piatti e spugnette",
                &["detersivo piatti", "spugnette"],
            ),
            ("metti in lista il caffè", &["caffè"]),
            (
                "Quando passi al super prendi le uova e il parmigiano per favore",
                &["uova", "parmigiano"],
            ),
            ("prendi il latte al supermercato", &["latte"]),
        ] {
            assert_eq!(items(text), want, "{text}");
        }
    }

    #[test]
    fn taking_missing_and_listing_are_not_always_shopping() {
        for text in [
            "prendi Luca alle 5",
            "prendi il pane",
            "passo a prendere le chiavi",
            "Al super non ci vado",
            "manca poco alla partita",
            "mancano due giorni",
            "mi manca Anna",
            "A cosa serve il modulo",
            "Aggiungi Marco alla lista degli invitati",
            "controlla la lista",
        ] {
            assert_eq!(propose_items(text), None, "{text}");
        }
        assert_eq!(split("manca il latte"), ["manca il latte"], "typed as is");
    }

    #[test]
    fn duplicates_are_dropped_by_key() {
        assert_eq!(items("comprare latte, il latte e Latte"), ["latte"]);
        assert_eq!(item_key("  L'Acqua   frizzante "), "acqua frizzante");
        assert_eq!(item_key("la"), "la");
    }
}
