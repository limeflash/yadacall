use std::rc::Rc;
use std::time::Instant;

use tinyasr::{DEFAULT_BEAM, Event, Models, Options, SAMPLE_RATE, Session, Transcription, Word};

use crate::library::{Library, pack_for};
use crate::protocol::{Mode, Open, Reply};
use crate::queue::{Queue, Step};

const AUTO: &str = "auto";
const DETECT_AFTER: usize = SAMPLE_RATE as usize * 3 / 2;
const DETECT_AGAIN: usize = SAMPLE_RATE as usize / 2;

/// Runs one recognition from its start to the last word. `None`: it was cancelled.
pub fn run(
    library: &mut Library,
    open: &Open,
    queue: &Queue,
    mut reply: impl FnMut(Reply),
) -> Result<Option<Reply>, String> {
    let mut heard = Vec::new();
    let mut over = false;
    let mut language = if open.language == AUTO {
        match detect(library, open, queue, &mut heard, &mut over)? {
            Detected::Language(language) => language,
            Detected::Silence => {
                return Ok(Some(Reply::Done {
                    session: open.session,
                    language: AUTO.into(),
                    words: Vec::new(),
                }));
            }
            Detected::Cancelled => return Ok(None),
        }
    } else {
        open.language.clone()
    };
    let pack =
        pack_for(&open.packs, &language).ok_or_else(|| format!("no model for `{language}`"))?;
    let models = library.model(&pack.path, open.mode == Mode::Live)?;
    let words = match open.mode {
        Mode::Live => match live(&models, &language, open, queue, heard, over, &mut reply)? {
            Some(said) if open.language == AUTO => {
                let (words, spoken) = settle(library, open, queue, said, language)?;
                language = spoken;
                words
            }
            said => said.map(|said| said.words),
        },
        Mode::File => file(&models, &language, open, queue, heard, over, DEFAULT_BEAM)?,
        Mode::Greedy => file(&models, &language, open, queue, heard, over, 1)?,
    };
    Ok(words.map(|words| Reply::Done {
        session: open.session,
        language,
        words: words.into_iter().map(Into::into).collect(),
    }))
}

enum Detected {
    Language(String),
    Silence,
    Cancelled,
}

fn detect(
    library: &mut Library,
    open: &Open,
    queue: &Queue,
    heard: &mut Vec<f32>,
    over: &mut bool,
) -> Result<Detected, String> {
    if let [only] = open.packs.as_slice()
        && let [language] = only.languages.as_slice()
    {
        return Ok(Detected::Language(language.clone()));
    }
    let mut enough = DETECT_AFTER;
    loop {
        while !*over && (open.mode != Mode::Live || heard.len() < enough) {
            match queue.next() {
                Step::Audio(pcm) => heard.extend(pcm),
                Step::End => *over = true,
                Step::Cancel => return Ok(Detected::Cancelled),
            }
        }
        if let Some(language) = library.detect(heard, &open.packs)? {
            return Ok(Detected::Language(language));
        }
        if *over {
            return Ok(Detected::Silence);
        }
        enough = heard.len() + DETECT_AGAIN;
    }
}

/// The words appear at once, and each finished sentence is heard again behind them: a live session
/// now and then loses the first word of a sentence.
struct Said {
    words: Vec<Word>,
    audio: Vec<f32>,
}

fn live(
    models: &Rc<Models>,
    language: &str,
    open: &Open,
    queue: &Queue,
    heard: Vec<f32>,
    mut over: bool,
    reply: &mut impl FnMut(Reply),
) -> Result<Option<Said>, String> {
    let started = Instant::now();
    let mut session = Session::new(
        models,
        language,
        Options {
            clock: Some(Box::new(move || started.elapsed().as_secs_f64())),
            ..Options::default()
        },
    )?;
    session.set_context_phrases(&words(open), 0.0);
    let mut careful = Transcription::new(models, language, DEFAULT_BEAM)?;
    careful.set_context_phrases(&words(open), 0.0);
    let mut careful_words = Vec::new();
    let mut committed = Vec::new();
    let mut audio = Vec::new();
    let mut pcm = heard;
    loop {
        if !pcm.is_empty() {
            audio.extend_from_slice(&pcm);
            careful.push(&pcm);
            let mut pending = None;
            for event in session.push(&pcm) {
                match event {
                    Event::Commit(words) => {
                        committed.extend(words);
                        pending.get_or_insert_default();
                    }
                    Event::Replace(words) => committed = words,
                    Event::Partial { open: sure, tail } => pending = Some([sure, tail].concat()),
                    Event::Eou { .. } => {}
                }
            }
            if let Some(pending) = pending {
                reply(Reply::Partial {
                    session: open.session,
                    committed: text(&committed),
                    open: text(&pending),
                });
            }
        }
        if over {
            break;
        }
        careful_words.extend(careful.by_ref().flatten());
        match queue.next() {
            Step::Audio(more) => pcm = more,
            Step::End => {
                over = true;
                pcm.clear();
            }
            Step::Cancel => return Ok(None),
        }
    }
    for event in session.finish() {
        match event {
            Event::Commit(words) => committed.extend(words),
            Event::Replace(words) => committed = words,
            Event::Partial { .. } | Event::Eou { .. } => {}
        }
    }
    careful.finish();
    careful_words.extend(careful.flatten());
    if careful_words.len() >= committed.len() {
        committed = careful_words;
    }
    Ok(Some(Said {
        words: committed,
        audio,
    }))
}

/// The language was guessed from the first moments. Now that all is said, a wrong guess shows,
/// and the take is recognised again in the right language.
fn settle(
    library: &mut Library,
    open: &Open,
    queue: &Queue,
    Said { words, audio }: Said,
    guessed: String,
) -> Result<(Option<Vec<Word>>, String), String> {
    let spoken = library
        .detect(&audio, &open.packs)?
        .unwrap_or_else(|| guessed.clone());
    if spoken == guessed && !words.is_empty() {
        return Ok((Some(words), guessed));
    }
    let pack = pack_for(&open.packs, &spoken).ok_or_else(|| format!("no model for `{spoken}`"))?;
    let models = library.model(&pack.path, false)?;
    for beam in [DEFAULT_BEAM, 1] {
        match file(&models, &spoken, open, queue, audio.clone(), true, beam)? {
            Some(again) if again.is_empty() => {}
            again => return Ok((again, spoken)),
        }
    }
    Ok((Some(words), guessed))
}

fn file(
    models: &Rc<Models>,
    language: &str,
    open: &Open,
    queue: &Queue,
    heard: Vec<f32>,
    mut over: bool,
    beam: usize,
) -> Result<Option<Vec<Word>>, String> {
    let mut transcription = Transcription::new(models, language, beam)?;
    transcription.set_context_phrases(&words(open), 0.0);
    transcription.push(&heard);
    drop(heard);
    let mut out = Vec::new();
    while !over {
        match queue.next() {
            Step::Audio(pcm) => transcription.push(&pcm),
            Step::End => over = true,
            Step::Cancel => return Ok(None),
        }
        if !over {
            out.extend(transcription.by_ref().flatten());
        }
    }
    transcription.finish();
    for piece in transcription {
        if queue.cancelled() {
            return Ok(None);
        }
        out.extend(piece);
    }
    Ok(Some(out))
}

fn words(open: &Open) -> Vec<&str> {
    open.words.iter().map(String::as_str).collect()
}

fn text(words: &[Word]) -> String {
    let mut out = String::new();
    for word in words {
        let spaced =
            !word.join && !word.text.starts_with('\n') && !out.is_empty() && !out.ends_with('\n');
        if spaced {
            out.push(' ');
        }
        out.push_str(&word.text);
    }
    out
}
