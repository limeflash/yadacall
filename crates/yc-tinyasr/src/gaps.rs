//! The model at times writes nothing for clear speech: a word cut in half at the start, another
//! accent or a second language is enough. What it left without words is heard again, whole and then
//! in parts.

use yc_core::Result;

use crate::{HeardWord, Mode};

pub(crate) const AUTO: &str = "auto";
const SAMPLE_RATE: f32 = 16_000.0;
/// Seconds without a word that are heard again: between words, and when there are none at all.
/// In shorter audio the model makes words up.
const GAP: f32 = 3.0;
const SILENT: f32 = 1.0;
/// Shorter audio, in seconds, is not divided any further.
const DIVISIBLE: f32 = 4.0;

/// One recognition: the words and the language they are in.
pub trait Hear {
    fn hear(&mut self, mode: Mode, pcm: &[f32], language: &str)
    -> Result<(Vec<HeardWord>, String)>;
}

/// Adds the words that were missed in 16 kHz speech.
pub fn fill_gaps(
    model: &mut dyn Hear,
    pcm: &[f32],
    words: Vec<HeardWord>,
) -> Result<Vec<HeardWord>> {
    if words.is_empty() {
        return if seconds(pcm) < SILENT {
            Ok(words)
        } else {
            hear_again(model, pcm)
        };
    }
    let mut filled = Vec::with_capacity(words.len());
    let mut covered = 0.0;
    for word in words {
        filled.extend(hear_gap(model, pcm, covered, word.start)?);
        covered = word.end.max(covered);
        filled.push(word);
    }
    filled.extend(hear_gap(model, pcm, covered, seconds(pcm))?);
    Ok(filled)
}

fn hear_gap(model: &mut dyn Hear, pcm: &[f32], from: f32, to: f32) -> Result<Vec<HeardWord>> {
    let sample = |at: f32| ((at * SAMPLE_RATE) as usize).min(pcm.len());
    if to - from < GAP {
        return Ok(Vec::new());
    }
    let gap = &pcm[sample(from)..sample(to)];
    if gap.len() == pcm.len() {
        return Ok(Vec::new());
    }
    Ok(moved(hear_again(model, gap)?, from))
}

fn hear_again(model: &mut dyn Hear, pcm: &[f32]) -> Result<Vec<HeardWord>> {
    let (words, language) = hear_both_ways(model, pcm, AUTO)?;
    let words = if words.is_empty() && language != AUTO {
        hear_parts(model, pcm, &language)?
    } else {
        words
    };
    if words.is_empty() {
        Ok(words)
    } else {
        fill_gaps(model, pcm, words)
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
