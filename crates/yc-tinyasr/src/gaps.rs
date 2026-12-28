//! The model at times writes nothing for clear speech: a word cut in half at the start, another
//! accent or a second language is enough. What it left without words is heard again, whole and then
//! in parts.

use std::ops::Range;

use yc_core::Result;

use crate::{HeardWord, Mode};

pub(crate) const AUTO: &str = "auto";
const SAMPLE_RATE: f32 = 16_000.0;
/// Seconds without a word that are heard again: between words, and when there are none at all.
/// In shorter audio the model makes words up.
const GAP: f32 = 3.0;
const SILENT: f32 = 1.0;
/// Seconds around a gap that help to hear it: cut out alone, a few words are easily missed.
const CONTEXT: f32 = 1.5;
/// Shorter audio, in seconds, is not divided any further, and its language is not guessed: a few
/// Russian words easily pass for Ukrainian or Turkish.
const DIVISIBLE: f32 = 4.0;

/// One recognition: the words and the language they are in.
pub trait Hear {
    fn hear(&mut self, mode: Mode, pcm: &[f32], language: &str)
    -> Result<(Vec<HeardWord>, String)>;
}

/// Adds the words that were missed in 16 kHz speech, which is mostly in `language`.
pub fn fill_gaps(
    model: &mut dyn Hear,
    pcm: &[f32],
    language: &str,
    words: Vec<HeardWord>,
) -> Result<Vec<HeardWord>> {
    if words.is_empty() {
        return if seconds(pcm) < SILENT {
            Ok(words)
        } else {
            hear_again(model, pcm, language)
        };
    }
    let mut filled = Vec::with_capacity(words.len());
    let mut covered = 0.0;
    for word in words {
        filled.extend(hear_gap(model, pcm, language, covered..word.start)?);
        covered = word.end.max(covered);
        filled.push(word);
    }
    filled.extend(hear_gap(model, pcm, language, covered..seconds(pcm))?);
    Ok(filled)
}

fn hear_gap(
    model: &mut dyn Hear,
    pcm: &[f32],
    language: &str,
    Range {
        start: from,
        end: to,
    }: Range<f32>,
) -> Result<Vec<HeardWord>> {
    let sample = |at: f32| ((at * SAMPLE_RATE) as usize).min(pcm.len());
    if to - from < GAP - 0.05 {
        return Ok(Vec::new());
    }
    let gap = &pcm[sample(from)..sample(to)];
    if gap.len() == pcm.len() {
        return Ok(Vec::new());
    }
    let words = moved(hear_again(model, gap, language)?, from);
    if words.is_empty() {
        hear_in_context(model, pcm, language, from..to)
    } else {
        Ok(words)
    }
}

fn hear_in_context(
    model: &mut dyn Hear,
    pcm: &[f32],
    language: &str,
    Range {
        start: from,
        end: to,
    }: Range<f32>,
) -> Result<Vec<HeardWord>> {
    let start = (from - CONTEXT).max(0.0);
    let sample = |at: f32| ((at * SAMPLE_RATE) as usize).min(pcm.len());
    let around = &pcm[sample(start)..sample(to + CONTEXT)];
    for mode in [Mode::File, Mode::Greedy] {
        let (words, _) = model.hear(mode, around, assumed(around, language))?;
        let mut words = moved(words, start);
        words.retain(|word| word.start >= from && word.end <= to);
        if !words.is_empty() {
            return Ok(words);
        }
    }
    Ok(Vec::new())
}

fn hear_again(model: &mut dyn Hear, pcm: &[f32], language: &str) -> Result<Vec<HeardWord>> {
    let (words, heard) = hear_both_ways(model, pcm, assumed(pcm, language))?;
    let words = if words.is_empty() && heard != AUTO {
        hear_parts(model, pcm, &heard)?
    } else {
        words
    };
    if words.is_empty() {
        Ok(words)
    } else {
        fill_gaps(model, pcm, language, words)
    }
}

fn assumed<'a>(pcm: &[f32], language: &'a str) -> &'a str {
    if seconds(pcm) < DIVISIBLE {
        language
    } else {
        AUTO
    }
}

/// The language comes from the whole, in a short part it is easily mistaken.
fn hear_parts(model: &mut dyn Hear, pcm: &[f32], language: &str) -> Result<Vec<HeardWord>> {
    if seconds(pcm) < DIVISIBLE {
        return Ok(Vec::new());
    }
    let cut = quietest(pcm);
    let mut heard = Vec::new();
    for (part, from) in [(&pcm[..cut], 0.0), (&pcm[cut..], seconds(&pcm[..cut]))] {
        let (mut words, _) = hear_both_ways(model, part, language)?;
        if words.is_empty() {
            words = hear_parts(model, part, language)?;
        }
        heard.extend(moved(words, from));
    }
    Ok(heard)
}

fn hear_both_ways(
    model: &mut dyn Hear,
    pcm: &[f32],
    language: &str,
) -> Result<(Vec<HeardWord>, String)> {
    let (words, language) = model.hear(Mode::File, pcm, language)?;
    if words.is_empty() && language != AUTO {
        model.hear(Mode::Greedy, pcm, &language)
    } else {
        Ok((words, language))
    }
}

fn moved(mut words: Vec<HeardWord>, by: f32) -> Vec<HeardWord> {
    for word in &mut words {
        word.start += by;
        word.end += by;
    }
    words
}

/// The quietest place in the middle half, where a word is least likely to be cut.
fn quietest(pcm: &[f32]) -> usize {
    const WINDOW: usize = 800;
    let quarter = pcm.len() / 4;
    (quarter..pcm.len() - quarter - WINDOW)
        .step_by(WINDOW / 2)
        .min_by_key(|at| {
            let energy: f32 = pcm[*at..at + WINDOW].iter().map(|s| s * s).sum();
            (energy * 1e6) as u64
        })
        .map_or(pcm.len() / 2, |at| at + WINDOW / 2)
}

fn seconds(pcm: &[f32]) -> f32 {
    pcm.len() as f32 / SAMPLE_RATE
}
