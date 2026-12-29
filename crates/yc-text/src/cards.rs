use std::ops::Range;

/// Digits read out one after another that make a bank card number. A phone number has fewer.
const CARD_DIGITS: usize = 13;
/// Words that may stand between two parts of a number: "yes, next one".
const WORDS_BETWEEN: usize = 3;
const HIDDEN: char = '•';

/// Hides card numbers in the lines of a conversation, also when they are read out in parts over
/// several lines, repeated by the other person, and followed by the expiry date and the code.
pub fn hide_card_numbers(lines: &mut [String]) {
    let mut found = Vec::new();
    let mut number = Number::default();
    for (index, line) in lines.iter().enumerate() {
        number.next_line();
        for (range, digits) in tokens(line) {
            if !digits {
                number.words += 1;
            } else {
                if !number.goes_on() {
                    found.extend(std::mem::take(&mut number).card());
                }
                number.add(index, range);
            }
        }
    }
    found.extend(number.card());
    for (index, range) in found.into_iter().rev() {
        let hidden = HIDDEN.to_string().repeat(range.len());
        lines[index].replace_range(range, &hidden);
    }
}

#[derive(Default)]
struct Number {
    parts: Vec<(usize, Range<usize>)>,
    digits: usize,
    /// Since the last part.
    words: usize,
    new_line: bool,
}

impl Number {
    fn next_line(&mut self) {
        self.new_line = true;
    }

    fn goes_on(&self) -> bool {
        self.words == 0
            || self.words <= WORDS_BETWEEN && (self.new_line || self.digits >= CARD_DIGITS)
    }

    fn add(&mut self, line: usize, range: Range<usize>) {
        self.digits += range.len();
        self.parts.push((line, range));
        self.words = 0;
        self.new_line = false;
    }

    fn card(self) -> Vec<(usize, Range<usize>)> {
        if self.digits >= CARD_DIGITS {
            self.parts
        } else {
            Vec::new()
        }
    }
}

/// Words and numbers of a line; `true` stands for a number.
fn tokens(line: &str) -> Vec<(Range<usize>, bool)> {
    let mut tokens: Vec<(Range<usize>, bool)> = Vec::new();
    for (at, character) in line.char_indices() {
        if !character.is_alphanumeric() {
            continue;
        }
        let end = at + character.len_utf8();
        let digit = character.is_ascii_digit();
        match tokens.last_mut() {
            Some((range, digits)) if range.end == at => {
                range.end = end;
                *digits &= digit;
            }
            _ => tokens.push((at..end, digit)),
        }
    }
    tokens
}
