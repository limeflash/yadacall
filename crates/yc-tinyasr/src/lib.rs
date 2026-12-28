//! TinyASR runs as a separate program, because it is licensed under the GPL and the app is not.
//! This crate starts that program and talks to it over its stdin and stdout.

mod gaps;
mod process;
mod recognizer;

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub use gaps::{Hear, fill_gaps};
pub use process::{Helper, Reply};
pub use recognizer::TinyAsr;

/// A model file and the languages it knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pack {
    pub path: PathBuf,
    pub languages: Vec<String>,
}

/// Where the program and the models it always needs are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub executable: PathBuf,
    pub assets: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Text appears while the person speaks.
    Live,
    /// A finished recording, slower and more accurate.
    File,
    /// A finished recording, with a simpler search that gives up on unclear speech less often.
    Greedy,
}

#[derive(Debug, Clone, Serialize)]
pub struct Request<'a> {
    pub mode: Mode,
    pub packs: &'a [Pack],
    /// A language code or `auto`.
    pub language: &'a str,
    /// Names and terms to listen for.
    pub words: &'a [String],
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HeardWord {
    pub text: String,
    /// Seconds from the start of the audio.
    pub start: f32,
    pub end: f32,
    /// Written without a space before it.
    pub join: bool,
}

/// Puts words together the way they are written.
pub fn join_words(words: &[HeardWord]) -> String {
    let mut text = String::new();
    for word in words {
        let spaced =
            !word.join && !word.text.starts_with('\n') && !text.is_empty() && !text.ends_with('\n');
        if spaced {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    text
}
