use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use yc_core::ports::{ModelInfo, SpeechRecognizer};
use yc_core::transcript::{Recognized, Word};
use yc_core::{Ms, Result};

use crate::gaps::{Hear, fill_gaps};
use crate::process::failed;
use crate::{HeardWord, Helper, Mode, Pack, Program, Reply, Request, join_words};

const MAX_CHUNK_MS: u64 = 25_000;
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

    fn run(&mut self, mode: Mode, pcm: &[f32], language: &str) -> Result<(Vec<HeardWord>, String)> {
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
                Ok(Reply::Done {
                    session,
                    language,
                    words,
                }) if session == current => return Ok((words, language)),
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
}

impl Hear for TinyAsr {
    fn hear(
        &mut self,
        mode: Mode,
        pcm: &[f32],
        language: &str,
    ) -> Result<(Vec<HeardWord>, String)> {
        self.run(mode, pcm, language)
            .inspect_err(|_| self.running = None)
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
        let (words, _) = self.hear(Mode::File, pcm, language)?;
        let words = fill_gaps(self, pcm, language, words)?;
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
