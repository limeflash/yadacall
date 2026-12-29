use std::path::PathBuf;
use std::time::Duration;

use rune::{Player, PlayerState};
use yc_app::backend::playback::waveform;
use yc_core::transcript::Turn;

use super::State;

pub const BARS: usize = 90;
const TICK: Duration = Duration::from_millis(200);
const SPEEDS: [f32; 3] = [1.0, 1.5, 2.0];

/// The recording being listened to on the meeting screen.
#[derive(Default)]
pub struct Playback {
    audio: Option<Player>,
    pub playing: bool,
    pub at_ms: u64,
    pub length_ms: u64,
    pub touched: bool,
    /// Loudness of each bar of the wave, from 0 to 1.
    pub levels: Vec<f32>,
    scrubbing: bool,
    speed: usize,
    run: u64,
}

impl Playback {
    pub fn new(path: Option<&PathBuf>, length_ms: u64) -> Self {
        Self {
            audio: path.map(|path| Player::audio(path.clone())),
            length_ms,
            ..Self::default()
        }
    }

    pub fn progress(&self) -> f32 {
        (self.at_ms as f64 / self.length_ms.max(1) as f64).min(1.0) as f32
    }

    pub fn speed(&self) -> f32 {
        SPEEDS[self.speed]
    }

    /// How many bytes of the turn's text have been heard, cut at a word; `None` when it isn't playing.
    pub fn heard(&self, turn: &Turn) -> Option<usize> {
        if !self.playing || !(turn.start_ms..turn.end_ms).contains(&self.at_ms) {
            return None;
        }
        let share = (self.at_ms - turn.start_ms) as f64 / (turn.end_ms - turn.start_ms) as f64;
        let near = turn
            .text
            .floor_char_boundary((turn.text.len() as f64 * share) as usize);
        let rest = &turn.text[near..];
        Some(near + rest.find(char::is_whitespace).unwrap_or(rest.len()))
    }

    /// Moves the head without moving the sound, while the wave is being dragged.
    pub fn scrub(&mut self, at_ms: u64) {
        self.at_ms = at_ms.min(self.length_ms);
        self.touched = true;
        self.scrubbing = true;
    }

    fn pause(&mut self) {
        self.playing = false;
        self.run += 1;
        if let Some(audio) = &self.audio {
            audio.pause();
        }
    }
}

impl State {
    pub fn toggle_playback(&mut self) {
        if self.meeting.playback.playing {
            self.pause_playback();
        } else {
            self.play();
        }
    }

    pub fn pause_playback(&mut self) {
        self.meeting.playback.pause();
    }

    pub fn play(&mut self) {
        let playback = &mut self.meeting.playback;
        let Some(audio) = &playback.audio else {
            return;
        };
        if playback.at_ms >= playback.length_ms {
            playback.at_ms = 0;
            audio.seek(0.0);
        }
        audio.set_rate(playback.speed());
        audio.play();
        playback.touched = true;
        playback.playing = true;
        playback.run += 1;
        let run = playback.run;
        self.follow_playback(run);
    }

    pub fn seek(&mut self, at_ms: u64) {
        let playback = &mut self.meeting.playback;
        playback.at_ms = at_ms.min(playback.length_ms);
        playback.touched = true;
        playback.scrubbing = false;
        if let Some(audio) = &playback.audio {
            audio.seek(playback.at_ms as f64 / 1000.0);
        }
    }

    pub fn play_from(&mut self, at_ms: u64) {
        self.seek(at_ms);
        self.play();
    }

    pub fn cycle_speed(&mut self) {
        let playback = &mut self.meeting.playback;
        playback.speed = (playback.speed + 1) % SPEEDS.len();
        if let Some(audio) = playback.audio.as_ref().filter(|_| playback.playing) {
            audio.set_rate(SPEEDS[playback.speed]);
        }
    }

    pub fn load_waveform(&mut self, path: PathBuf) {
        let id = self.meeting.id.clone();
        self.request(
            move |_| async move {
                tokio::task::spawn_blocking(move || waveform(&path, BARS))
                    .await
                    .map_err(|e| yc_core::Error::Storage(e.to_string()))?
            },
            move |s, levels, _| {
                if s.meeting.id == id {
                    s.meeting.playback.levels = levels;
                }
            },
        );
    }

    fn follow_playback(&self, run: u64) {
        self.later(TICK, move |s, _| {
            let playback = &mut s.meeting.playback;
            if playback.run != run {
                return false;
            }
            let Some(audio) = &playback.audio else {
                return false;
            };
            if matches!(audio.state(), PlayerState::Ended | PlayerState::Failed(_)) {
                playback.at_ms = playback.length_ms;
                playback.pause();
                return true;
            }
            if !audio.is_seeking() && !playback.scrubbing {
                playback.at_ms = (audio.time() * 1000.0) as u64;
            }
            s.follow_playback(run);
            true
        });
    }
}
