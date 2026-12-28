use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use yc_core::ports::{ModelInfo, SpeechRecognizer};
use yc_core::transcript::{Recognized, Word};
use yc_core::{Ms, Result};

use crate::process::failed;
use crate::{HeardWord, Helper, Mode, Pack, Program, Reply, Request, join_words};

const AUTO: &str = "auto";
const MAX_CHUNK_MS: u64 = 25_000;
const SAMPLE_RATE: f32 = 16_000.0;
/// Seconds without a word that are listened to again: between words, and when there are none at all.
/// In shorter audio the simpler search makes words up.
const GAP: f32 = 3.0;
const SILENT: f32 = 1.0;
/// Far longer than a chunk takes, even on a busy computer.
const TIMEOUT: Duration = Duration::from_secs(120);

/// Recognises speech regions of calls with the installed packs.
pub struct TinyAsr {
    program: Program,
    packs: Vec<Pack>,
    words: Vec<String>,
    info: ModelInfo,
    running: Option<(Helper, Receiver<Reply>)>,
}

impl TinyAsr {
    pub fn start(
        id: String,
        program: Program,
        packs: Vec<Pack>,
        words: Vec<String>,
    ) -> Result<Self> {
        let mut this = Self {
            program,
            packs,
            words,
            info: ModelInfo {
                id,
                backend: "cpu".into(),
            },
            running: None,
        };
        this.helper()?;
        Ok(this)
    }

    fn helper(&mut self) -> Result<&mut (Helper, Receiver<Reply>)> {
        if self.running.is_none() {
            let (sender, replies) = channel();
            let helper = Helper::start(&self.program, move |reply| {
                let _ = sender.send(reply);
            })?;
            self.running = Some((helper, replies));
        }
        self.running
            .as_mut()
            .ok_or_else(|| failed("the program did not start"))
    }

    fn hear(&mut self, mode: Mode, pcm: &[f32], language: &str) -> Result<Vec<HeardWord>> {
        self.run(mode, pcm, language)
            .inspect_err(|_| self.running = None)
    }

    fn run(&mut self, mode: Mode, pcm: &[f32], language: &str) -> Result<Vec<HeardWord>> {
        let packs = self.packs.clone();
        let words = self.words.clone();
        let (helper, replies) = self.helper()?;
        let current = helper.open(&Request {
            mode,
            packs: &packs,
            language,
            words: &words,
        })?;
        helper.audio(pcm)?;
        helper.end()?;
        loop {
            match replies.recv_timeout(TIMEOUT) {
                Ok(Reply::Done { session, words, .. }) if session == current => return Ok(words),
                Ok(Reply::Failed { session, message })
                    if session.is_none_or(|session| session == current) =>
                {
                    return Err(failed(message));
                }
                Ok(Reply::Gone) | Err(RecvTimeoutError::Disconnected) => {
                    return Err(failed("the program ended unexpectedly"));
                }
                Err(RecvTimeoutError::Timeout) => return Err(failed("no answer in time")),
                Ok(_) => {}
            }
        }
    }

    /// Listens again to the parts without words: they may be unclear or in another language.
    fn fill_gaps(&mut self, pcm: &[f32], words: Vec<HeardWord>) -> Result<Vec<HeardWord>> {
        let mut filled = Vec::with_capacity(words.len());
        let mut covered = 0.0;
        for word in words {
            filled.extend(self.hear_gap(pcm, covered, word.start)?);
            covered = word.end.max(covered);
            filled.push(word);
        }
        filled.extend(self.hear_gap(pcm, covered, pcm.len() as f32 / SAMPLE_RATE)?);
        Ok(filled)
    }

    fn hear_gap(&mut self, pcm: &[f32], from: f32, to: f32) -> Result<Vec<HeardWord>> {
        let sample = |at: f32| ((at * SAMPLE_RATE) as usize).min(pcm.len());
        if to - from < GAP {
            return Ok(Vec::new());
        }
        let gap = &pcm[sample(from)..sample(to)];
        if gap.len() == pcm.len() {
            return Ok(Vec::new());
        }
        let mut words = self.hear(Mode::Greedy, gap, AUTO)?;
        words = self.fill_gaps(gap, words)?;
        for word in &mut words {
            word.start += from;
            word.end += from;
        }
        Ok(words)
    }
}

impl SpeechRecognizer for TinyAsr {
    fn info(&self) -> &ModelInfo {
        &self.info
    }

    fn max_chunk_ms(&self) -> u64 {
        MAX_CHUNK_MS
    }

    fn recognize(&mut self, pcm: &[f32], language: &str) -> Result<Vec<Recognized>> {
        let mut words = self.hear(Mode::File, pcm, language)?;
        if words.is_empty() && language != AUTO {
            // Told one language, the model is silent about every other.
            words = self.hear(Mode::File, pcm, AUTO)?;
        }
        if words.is_empty() && pcm.len() as f32 >= SILENT * SAMPLE_RATE {
            words = self.hear(Mode::Greedy, pcm, AUTO)?;
        }
        let words = self.fill_gaps(pcm, words)?;
        Ok(sentence(&words).into_iter().collect())
    }
}

fn sentence(words: &[HeardWord]) -> Option<Recognized> {
    Some(Recognized {
        start_ms: ms(words.first()?.start),
        end_ms: ms(words.last()?.end),
        text: join_words(words),
        words: words
            .iter()
            .map(|word| Word {
                start_ms: ms(word.start),
                end_ms: ms(word.end),
                text: word.text.clone(),
            })
            .collect(),
        confidence: None,
    })
}

fn ms(seconds: f32) -> Ms {
    (f64::from(seconds) * 1000.0).round().max(0.0) as Ms
}
