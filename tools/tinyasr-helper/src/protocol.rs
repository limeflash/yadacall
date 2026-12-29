use std::io::{self, Read, Write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

const MAX_FRAME: u32 = 256 << 20;

#[derive(Deserialize)]
pub struct Pack {
    pub path: PathBuf,
    pub languages: Vec<String>,
}

#[derive(Deserialize)]
pub struct Load {
    pub packs: Vec<Pack>,
    pub language: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Live,
    File,
    Greedy,
}

#[derive(Deserialize)]
pub struct Open {
    pub session: u64,
    pub mode: Mode,
    pub packs: Vec<Pack>,
    pub language: String,
    #[serde(default)]
    pub words: Vec<String>,
}

pub enum Request {
    Load(Load),
    Open(Open),
    Audio(Vec<f32>),
    End,
    Cancel,
}

#[derive(Serialize)]
pub struct Word {
    pub text: String,
    pub start: f32,
    pub end: f32,
    pub join: bool,
}

impl From<tinyasr::Word> for Word {
    fn from(word: tinyasr::Word) -> Self {
        Self {
            text: word.text,
            start: word.start,
            end: word.end,
            join: word.join,
        }
    }
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Reply {
    Ready {
        version: u32,
    },
    Partial {
        session: u64,
        committed: String,
        open: String,
    },
    Done {
        session: u64,
        language: String,
        words: Vec<Word>,
    },
    Error {
        session: Option<u64>,
        message: String,
    },
}

impl Reply {
    fn kind(&self) -> u8 {
        match self {
            Self::Ready { .. } => 1,
            Self::Partial { .. } => 2,
            Self::Done { .. } => 3,
            Self::Error { .. } => 4,
        }
    }
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

/// The next request, or `None` once the other side has closed the pipe.
pub fn read(input: &mut impl Read) -> io::Result<Option<Request>> {
    let mut head = [0u8; 5];
    match input.read_exact(&mut head) {
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        other => other?,
    }
    let length = u32::from_le_bytes([head[1], head[2], head[3], head[4]]);
    if length > MAX_FRAME {
        return Err(invalid(format!("a frame of {length} bytes")));
    }
    let mut body = vec![0u8; length as usize];
    input.read_exact(&mut body)?;
    let json = |error: serde_json::Error| invalid(error.to_string());
    Ok(Some(match head[0] {
        1 => Request::Load(serde_json::from_slice(&body).map_err(json)?),
        2 => Request::Open(serde_json::from_slice(&body).map_err(json)?),
        3 => Request::Audio(
            body.as_chunks::<4>()
                .0
                .iter()
                .map(|sample| f32::from_le_bytes(*sample))
                .collect(),
        ),
        4 => Request::End,
        5 => Request::Cancel,
        other => return Err(invalid(format!("frame kind {other}"))),
    }))
}

pub fn write(output: &mut impl Write, reply: &Reply) -> io::Result<()> {
    let body = serde_json::to_vec(reply)?;
    let length = u32::try_from(body.len()).map_err(|_| invalid("the reply is too long"))?;
    output.write_all(&[reply.kind()])?;
    output.write_all(&length.to_le_bytes())?;
    output.write_all(&body)?;
    output.flush()
}
