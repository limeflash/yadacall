use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Sender, channel};
use std::thread;

use serde::{Deserialize, Serialize};
use yc_core::{Error, Result};

use crate::{HeardWord, Pack, Program, Request};

const LOAD: u8 = 1;
const OPEN: u8 = 2;
const AUDIO: u8 = 3;
const END: u8 = 4;
const CANCEL: u8 = 5;

const PARTIAL: u8 = 2;
const DONE: u8 = 3;
const ERROR: u8 = 4;

/// What the program says. Every answer names the recognition it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    Partial {
        session: u64,
        committed: String,
        open: String,
    },
    Done {
        session: u64,
        language: String,
        words: Vec<HeardWord>,
    },
    Failed {
        session: Option<u64>,
        message: String,
    },
    /// The program has ended and answers nothing more.
    Gone,
}

/// The running program. It ends together with this value.
pub struct Helper {
    child: Child,
    /// Written on a thread of its own: a program that hangs must not hold up the microphone.
    input: Option<Sender<Vec<u8>>>,
    sessions: u64,
}

impl Helper {
    /// `on_reply` is called on a thread of its own.
    pub fn start(
        program: &Program,
        mut on_reply: impl FnMut(Reply) + Send + 'static,
    ) -> Result<Self> {
        let mut command = Command::new(&program.executable);
        command
            .arg(&program.assets)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command
            .spawn()
            .map_err(|error| failed(format!("{}: {error}", program.executable.display())))?;
        let input = match child.stdin.take() {
            Some(mut stdin) => {
                let (input, messages) = channel::<Vec<u8>>();
                thread::Builder::new()
                    .name("yc-tinyasr-input".into())
                    .spawn(move || {
                        for message in messages {
                            let written = stdin.write_all(&message).and_then(|()| stdin.flush());
                            if let Err(error) = written {
                                tracing::warn!("tinyasr takes no more input: {error}");
                                return;
                            }
                        }
                    })?;
                Some(input)
            }
            None => None,
        };
        if let Some(stderr) = child.stderr.take() {
            thread::Builder::new()
                .name("yc-tinyasr-log".into())
                .spawn(move || {
                    for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                        tracing::warn!("tinyasr: {line}");
                    }
                })?;
        }
        if let Some(stdout) = child.stdout.take() {
            thread::Builder::new()
                .name("yc-tinyasr".into())
                .spawn(move || {
                    let mut output = BufReader::new(stdout);
                    loop {
                        match read(&mut output) {
                            Ok(Some(reply)) => on_reply(reply),
                            Ok(None) => {}
                            Err(_) => break,
                        }
                    }
                    on_reply(Reply::Gone);
                })?;
        }
        Ok(Self {
            child,
            input,
            sessions: 0,
        })
    }

    /// Gets the model for `language` into memory ahead of time.
    pub fn load(&mut self, packs: &[Pack], language: &str) -> Result<()> {
        #[derive(Serialize)]
        struct Load<'a> {
            packs: &'a [Pack],
            language: &'a str,
        }
        self.send_json(LOAD, &Load { packs, language })
    }

    /// Starts a recognition and returns its number.
    pub fn open(&mut self, request: &Request) -> Result<u64> {
        #[derive(Serialize)]
        struct Open<'a> {
            session: u64,
            #[serde(flatten)]
            request: &'a Request<'a>,
        }
        self.sessions += 1;
        let session = self.sessions;
        self.send_json(OPEN, &Open { session, request })?;
        Ok(session)
    }

    /// 16 kHz mono.
    pub fn audio(&mut self, pcm: &[f32]) -> Result<()> {
        let bytes: Vec<u8> = pcm.iter().flat_map(|sample| sample.to_le_bytes()).collect();
        self.send(AUDIO, &bytes)
    }

    /// The audio is over: [`Reply::Done`] follows.
    pub fn end(&mut self) -> Result<()> {
        self.send(END, &[])
    }

    pub fn cancel(&mut self) -> Result<()> {
        self.send(CANCEL, &[])
    }

    fn send_json(&mut self, kind: u8, value: &impl Serialize) -> Result<()> {
        let body = serde_json::to_vec(value).map_err(|error| failed(error.to_string()))?;
        self.send(kind, &body)
    }

    fn send(&mut self, kind: u8, body: &[u8]) -> Result<()> {
        let length = u32::try_from(body.len()).map_err(|_| failed("too much audio at once"))?;
        let mut message = Vec::with_capacity(5 + body.len());
        message.push(kind);
        message.extend(length.to_le_bytes());
        message.extend(body);
        self.input
            .as_ref()
            .and_then(|input| input.send(message).ok())
            .ok_or_else(|| failed("the program takes no input"))
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.input.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn read(output: &mut impl Read) -> std::io::Result<Option<Reply>> {
    #[derive(Deserialize)]
    struct Partial {
        session: u64,
        committed: String,
        open: String,
    }
    #[derive(Deserialize)]
    struct Done {
        session: u64,
        language: String,
        words: Vec<HeardWord>,
    }
    #[derive(Deserialize)]
    struct Failed {
        session: Option<u64>,
        message: String,
    }

    let mut head = [0u8; 5];
    output.read_exact(&mut head)?;
    let length = u32::from_le_bytes([head[1], head[2], head[3], head[4]]);
    let mut body = Vec::new();
    output.take(u64::from(length)).read_to_end(&mut body)?;
    Ok(match head[0] {
        PARTIAL => {
            let Partial {
                session,
                committed,
                open,
            } = serde_json::from_slice(&body)?;
            Some(Reply::Partial {
                session,
                committed,
                open,
            })
        }
        DONE => {
            let Done {
                session,
                language,
                words,
            } = serde_json::from_slice(&body)?;
            Some(Reply::Done {
                session,
                language,
                words,
            })
        }
        ERROR => {
            let Failed { session, message } = serde_json::from_slice(&body)?;
            Some(Reply::Failed { session, message })
        }
        _ => None,
    })
}

pub(crate) fn failed(message: impl Into<String>) -> Error {
    Error::Model {
        model: "tinyasr".into(),
        message: message.into(),
    }
}
