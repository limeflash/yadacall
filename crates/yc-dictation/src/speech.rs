use std::borrow::Cow;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use yc_audio::raise_quiet;
use yc_core::ports::SpeechRecognizer;
use yc_core::{Error, Result, SAMPLE_RATE};
use yc_tinyasr::{
    Hear, HeardWord, Helper, Mode, Pack, Program, Reply, Request, fill_gaps, join_words,
};

const AUTO: &str = "auto";
const ANSWER: Duration = Duration::from_secs(60);
/// Speech is recognised in pieces of this length while the person still talks.
const PIECE: usize = SAMPLE_RATE as usize * 20;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Heard {
    pub text: String,
    pub language: Option<String>,
}

/// Turns one take into text; the audio comes while it is spoken.
pub trait Speech: Send {
    fn begin(&mut self) -> Result<()>;
    /// 16 kHz mono.
    fn audio(&mut self, pcm: &[f32]) -> Result<()>;
    /// The words so far, if they have changed.
    fn words(&mut self) -> Option<String> {
        None
    }
    fn finish(&mut self) -> Result<Heard>;
    fn cancel(&mut self);
}

/// TinyASR recognises as the words come, so the text is ready right after the last one.
pub struct TinySpeech {
    program: Program,
    packs: Vec<Pack>,
    words: Vec<String>,
    running: Option<(Helper, Receiver<Reply>)>,
    session: Option<u64>,
    /// The whole take, for a second try if the program breaks down.
    take: Vec<f32>,
}

impl TinySpeech {
    pub fn start(program: Program, packs: Vec<Pack>, words: Vec<String>) -> Result<Self> {
        let mut this = Self {
            program,
            packs,
            words,
            running: None,
            session: None,
            take: Vec::new(),
        };
        let packs = this.packs.clone();
        this.helper()?.0.load(&packs, AUTO)?;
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
        self.running.as_mut().ok_or(Error::Cancelled)
    }

    fn open(&mut self, mode: Mode, language: &str) -> Result<()> {
        let (packs, words) = (self.packs.clone(), self.words.clone());
        let session = self.helper()?.0.open(&Request {
            mode,
            packs: &packs,
            language,
            words: &words,
        })?;
        self.session = Some(session);
        Ok(())
    }

    fn answer(&mut self) -> Result<(Vec<HeardWord>, String)> {
        let current = self.session.ok_or(Error::Cancelled)?;
        let (helper, replies) = self.running.as_mut().ok_or(Error::Cancelled)?;
        helper.end()?;
        loop {
            match replies.recv_timeout(ANSWER) {
                Ok(Reply::Done {
                    session,
                    language,
                    words,
                }) if session == current => {
                    return Ok((words, language));
                }
                Ok(Reply::Failed { session, message })
                    if session.is_none_or(|session| session == current) =>
                {
                    return Err(broken(message));
                }
                Ok(Reply::Gone) | Err(RecvTimeoutError::Disconnected) => {
                    return Err(broken("the program ended unexpectedly"));
                }
                Err(RecvTimeoutError::Timeout) => return Err(broken("no answer in time")),
                Ok(_) => {}
            }
        }
    }
}

impl Hear for TinySpeech {
    fn hear(
        &mut self,
        mode: Mode,
        pcm: &[f32],
        language: &str,
    ) -> Result<(Vec<HeardWord>, String)> {
        self.open(mode, language)?;
        self.helper()?.0.audio(pcm)?;
        self.answer()
    }
}

impl Speech for TinySpeech {
    fn begin(&mut self) -> Result<()> {
        self.take.clear();
        self.open(Mode::Live, AUTO).or_else(|_| {
            self.running = None;
            self.open(Mode::Live, AUTO)
        })
    }

    fn audio(&mut self, pcm: &[f32]) -> Result<()> {
        self.take.extend_from_slice(pcm);
        if let Some((helper, _)) = &mut self.running
            && let Err(error) = helper.audio(pcm)
        {
            tracing::warn!("{error}, the take is recognised again at the end");
            self.running = None;
        }
        Ok(())
    }

    fn words(&mut self) -> Option<String> {
        let (_, replies) = self.running.as_ref()?;
        let mut words = None;
        let mut broken = false;
        for reply in replies.try_iter() {
            match reply {
                Reply::Partial {
                    session,
                    committed,
                    open,
                } if Some(session) == self.session => {
                    let gap = if committed.is_empty() || open.is_empty() {
                        ""
                    } else {
                        " "
                    };
                    words = Some(format!("{committed}{gap}{open}"));
                }
                Reply::Failed { session, .. } if session.is_none() || session == self.session => {
                    broken = true;
                }
                Reply::Gone => broken = true,
                _ => {}
            }
        }
        if broken {
            self.running = None;
        }
        words
    }

    fn finish(&mut self) -> Result<Heard> {
        let take = std::mem::take(&mut self.take);
        let take = raise_quiet(&take);
        let heard = match &take {
            Cow::Borrowed(_) => self.answer(),
            Cow::Owned(raised) => {
                self.cancel();
                self.hear(Mode::Live, raised, AUTO)
            }
        };
        let (words, language) = heard.or_else(|error| {
            tracing::warn!("{error}, trying once more");
            self.running = None;
            self.hear(Mode::File, &take, AUTO)
        })?;
        let words = fill_gaps(self, &take, &language, words.clone()).unwrap_or_else(|error| {
            tracing::warn!("{error}, the gaps stay without words");
            self.running = None;
            words
        });
        Ok(Heard {
            text: join_words(&words),
            language: (language != AUTO).then_some(language),
        })
    }

    fn cancel(&mut self) {
        self.take.clear();
        self.session = None;
        if let Some((helper, _)) = &mut self.running
            && helper.cancel().is_err()
        {
            self.running = None;
        }
    }
}

/// Any other model: hears the take piece by piece, each one whole.
pub struct WholeSpeech {
    model: Box<dyn SpeechRecognizer>,
    piece: usize,
    pending: Vec<f32>,
    text: String,
}

impl WholeSpeech {
    pub fn new(model: Box<dyn SpeechRecognizer>) -> Self {
        let longest = model.max_chunk_ms() as usize * SAMPLE_RATE as usize / 1000;
        Self {
            model,
            piece: PIECE.min(longest),
            pending: Vec::new(),
            text: String::new(),
        }
    }

    fn recognize(&mut self, pcm: &[f32]) -> Result<()> {
        for part in self.model.recognize(&raise_quiet(pcm), AUTO)? {
            let text = part.text.trim();
            if !text.is_empty() {
                if !self.text.is_empty() {
                    self.text.push(' ');
                }
                self.text.push_str(text);
            }
        }
        Ok(())
    }
}

impl Speech for WholeSpeech {
    fn begin(&mut self) -> Result<()> {
        self.cancel();
        Ok(())
    }

    fn audio(&mut self, pcm: &[f32]) -> Result<()> {
        self.pending.extend_from_slice(pcm);
        while self.pending.len() >= self.piece {
            let cut = quietest(&self.pending[..self.piece]);
            let rest = self.pending.split_off(cut);
            let piece = std::mem::replace(&mut self.pending, rest);
            self.recognize(&piece)?;
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<Heard> {
        const SHORTEST: usize = SAMPLE_RATE as usize / 2;
        let mut rest = std::mem::take(&mut self.pending);
        if rest.len() < SHORTEST {
            rest.resize(SHORTEST, 0.0);
        }
        self.recognize(&rest)?;
        Ok(Heard {
            text: std::mem::take(&mut self.text),
            language: None,
        })
    }

    fn cancel(&mut self) {
        self.pending.clear();
        self.text.clear();
    }
}

/// The quietest place in the second half, where a word is least likely to be cut.
fn quietest(pcm: &[f32]) -> usize {
    const WINDOW: usize = SAMPLE_RATE as usize / 20;
    let from = pcm.len() / 2;
    (from..pcm.len().saturating_sub(WINDOW))
        .step_by(WINDOW / 2)
        .map(|at| {
            let energy: f32 = pcm[at..at + WINDOW].iter().map(|s| s * s).sum();
            (energy, at + WINDOW / 2)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(pcm.len(), |(_, at)| at)
}

fn broken(message: impl Into<String>) -> Error {
    Error::Model {
        model: "tinyasr".into(),
        message: message.into(),
    }
}
