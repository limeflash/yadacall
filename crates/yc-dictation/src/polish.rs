//! Cleans up spoken text with rules only, so nothing is ever made up.

const ENGLISH_FILLERS: [&str; 7] = ["um", "umm", "uh", "uhh", "uhm", "erm", "er"];

const RUSSIAN_SMALL: [&str; 40] = [
    "а",
    "без",
    "бы",
    "в",
    "во",
    "вот",
    "для",
    "до",
    "если",
    "и",
    "из",
    "или",
    "к",
    "как",
    "когда",
    "мне",
    "мы",
    "на",
    "не",
    "но",
    "ну",
    "о",
    "об",
    "он",
    "она",
    "они",
    "от",
    "по",
    "под",
    "при",
    "с",
    "со",
    "то",
    "ты",
    "у",
    "что",
    "чтобы",
    "это",
    "я",
    "мой",
];
const ENGLISH_SMALL: [&str; 24] = [
    "a", "an", "and", "at", "but", "for", "he", "i", "if", "in", "is", "it", "my", "of", "on",
    "or", "she", "so", "the", "they", "to", "we", "with", "you",
];

/// Words that announce a correction: what follows replaces what was said before.
const CORRECTIONS: [&[&str]; 9] = [
    &["ой", "нет"],
    &["ой"],
    &["то", "есть", "нет"],
    &["нет", "вернее"],
    &["вернее"],
    &["точнее"],
    &["no", "wait"],
    &["scratch", "that"],
    &["i", "mean"],
];
const REACH: usize = 5;

const DAYS: [&str; 7] = [
    "понедельник",
    "вторник",
    "сред",
    "четверг",
    "пятниц",
    "суббот",
    "воскресень",
];
const ENGLISH_DAYS: [&str; 7] = [
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];
const MONTHS: [&str; 12] = [
    "январ",
    "феврал",
    "март",
    "апрел",
    "мая",
    "июн",
    "июл",
    "август",
    "сентябр",
    "октябр",
    "ноябр",
    "декабр",
];
const NUMBERS: [&str; 19] = [
    "один",
    "одну",
    "два",
    "две",
    "три",
    "четыре",
    "пять",
    "шесть",
    "семь",
    "восемь",
    "девять",
    "десять",
    "двадцать",
    "тридцать",
    "сорок",
    "пятьдесят",
    "сто",
    "двести",
    "тысяч",
];

/// A word with everything around it.
#[derive(Clone)]
struct Piece {
    gap: String,
    lead: String,
    core: String,
    trail: String,
}

impl Piece {
    fn is(&self, word: &str) -> bool {
        self.core.to_lowercase() == word
    }

    fn ends_sentence(&self) -> bool {
        self.trail.contains(['.', '!', '?', '…', ':', ';'])
    }
}

/// Drops hesitations, stutters and corrected slips. `language` may be unknown.
pub fn polish(text: &str, language: Option<&str>) -> String {
    let english = language.is_none_or(|language| language.starts_with("en"));
    let mut pieces = split(text);
    drop_fillers(&mut pieces, english);
    drop_corrected(&mut pieces);
    drop_stutters(&mut pieces, english);
    join(&pieces)
}

/// The first letter of the text in upper case.
pub fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

fn split(text: &str) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let word_at = rest
            .find(|c: char| !c.is_whitespace())
            .unwrap_or(rest.len());
        let (gap, after) = rest.split_at(word_at);
        let end = after.find(char::is_whitespace).unwrap_or(after.len());
        let (token, next) = after.split_at(end);
        rest = next;
        if token.is_empty() {
            break;
        }
        let Some(from) = token.find(char::is_alphanumeric) else {
            match pieces.last_mut() {
                Some(last) => last.trail.push_str(&format!("{gap}{token}")),
                None => pieces.push(Piece {
                    gap: gap.into(),
                    lead: token.into(),
                    core: String::new(),
                    trail: String::new(),
                }),
            }
            continue;
        };
        let to = token
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_alphanumeric())
            .map_or(token.len(), |(at, c)| at + c.len_utf8());
        pieces.push(Piece {
            gap: gap.into(),
            lead: token[..from].into(),
            core: token[from..to].into(),
            trail: token[to..].into(),
        });
    }
    pieces
}

fn join(pieces: &[Piece]) -> String {
    let mut text = String::new();
    for piece in pieces {
        if !text.is_empty() {
            text.push_str(&piece.gap);
        }
        text.push_str(&piece.lead);
        text.push_str(&piece.core);
        text.push_str(&piece.trail);
    }
    text.trim().to_owned()
}

/// Takes the pieces `from..to` out and leaves the sentence around them whole.
fn cut(pieces: &mut Vec<Piece>, from: usize, to: usize) {
    if from >= to || to > pieces.len() {
        return;
    }
    let first = pieces[from].clone();
    let last = pieces[to - 1].clone();
    let starts = from == 0 || pieces[from - 1].ends_sentence();
    pieces.drain(from..to);
    if let Some(next) = pieces.get_mut(from) {
        next.gap.clone_from(&first.gap);
        if starts && first.core.starts_with(char::is_uppercase) && !last.ends_sentence() {
            next.core = capitalized(&next.core);
        }
    }
    if last.ends_sentence()
        && from > 0
        && let Some(previous) = pieces.get_mut(from - 1)
        && !previous.ends_sentence()
    {
        previous.trail = last.trail;
    }
}

fn drop_fillers(pieces: &mut Vec<Piece>, english: bool) {
    let mut at = 0;
    while at < pieces.len() {
        if is_filler(&pieces[at].core, english) {
            cut(pieces, at, at + 1);
        } else {
            at += 1;
        }
    }
}

fn is_filler(word: &str, english: bool) -> bool {
    if word.chars().skip(1).any(char::is_uppercase) {
        return false;
    }
    let word = word.to_lowercase();
    if english && ENGLISH_FILLERS.contains(&word.as_str()) {
        return true;
    }
    let hyphenated = word.contains('-');
    let letters: Vec<char> = word.chars().filter(|c| *c != '-').collect();
    let mut shape = letters.clone();
    shape.dedup();
    match shape.as_slice() {
        ['э'] | ['э', 'м'] | ['х', 'м'] => true,
        ['а'] => letters.len() >= 2,
        ['м'] => letters.len() >= 3 || (hyphenated && letters.len() >= 2),
        _ => false,
    }
}

fn drop_stutters(pieces: &mut Vec<Piece>, english: bool) {
    let mut at = 0;
    while at + 1 < pieces.len() {
        let word = pieces[at].core.to_lowercase();
        let small = RUSSIAN_SMALL.contains(&word.as_str())
            || (english && ENGLISH_SMALL.contains(&word.as_str()));
        let pause = matches!(
            pieces[at].trail.as_str(),
            "" | "," | "..." | "…" | "-" | " —" | " –"
        );
        if small && pause && pieces[at + 1].is(&word) && !pieces[at + 1].gap.contains('\n') {
            let next = pieces.remove(at + 1);
            pieces[at].trail = next.trail;
        } else {
            at += 1;
        }
    }
}

/// "В среду, ой, в четверг" becomes "в четверг". Only when what follows clearly takes the place of
/// something said just before.
fn drop_corrected(pieces: &mut Vec<Piece>) {
    let mut at = 1;
    while at < pieces.len() {
        let marker = CORRECTIONS.iter().find(|words| {
            words.len() < pieces.len() - at
                && words
                    .iter()
                    .zip(&pieces[at..])
                    .all(|(word, piece)| piece.is(word))
        });
        let Some(marker) = marker else {
            at += 1;
            continue;
        };
        let new = at + marker.len();
        if pieces[at..new].iter().any(Piece::ends_sentence) || pieces[at - 1].ends_sentence() {
            at += 1;
            continue;
        }
        let sentence = pieces[..at]
            .iter()
            .rposition(Piece::ends_sentence)
            .map_or(0, |end| end + 1);
        let from = sentence.max(at.saturating_sub(REACH));
        let first = pieces[new].core.to_lowercase();
        let replaced = pieces[from..at]
            .iter()
            .rposition(|piece| piece.is(&first))
            .map(|found| from + found)
            .or_else(|| same_kind(&pieces[at - 1].core, &first).then_some(at - 1));
        match replaced {
            Some(old) => {
                cut(pieces, old, new);
                at = old.max(1);
            }
            None => at = new,
        }
    }
}

fn same_kind(a: &str, b: &str) -> bool {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let number = |word: &str| {
        word.starts_with(|c: char| c.is_ascii_digit())
            || NUMBERS.iter().any(|known| word.starts_with(known))
    };
    let one_of = |words: &[&str]| {
        words.iter().any(|known| a.starts_with(known))
            && words.iter().any(|known| b.starts_with(known))
    };
    (number(&a) && number(&b)) || one_of(&DAYS) || one_of(&ENGLISH_DAYS) || one_of(&MONTHS)
}
