//! Quiet speech made loud enough to recognise. A call app that holds the microphone can leave us a
//! track tens of dB below normal speech. Only what the models hear is raised, never the recording.

use std::borrow::Cow;
use std::collections::VecDeque;

use yc_core::SAMPLE_RATE;

const FRAME: usize = SAMPLE_RATE as usize / 50;
/// The level counts once this many frames (100 ms) reach it, so a click does not pass for speech.
const REACHED: usize = 5;
const BLOCK_FRAMES: usize = 50;
/// Blocks (seconds) a level is remembered for.
const MEMORY: usize = 60;

/// Loudness as mean square. Speech below `NORMAL` (-35 dBFS) is quiet and is raised to `TARGET`
/// (-20 dBFS), sound below `NOISE` (-60 dBFS) is left alone.
const NORMAL: f32 = 3.2e-4;
const TARGET: f32 = 1e-2;
const NOISE: f32 = 1e-6;
const OFFSET_PACE: f32 = 0.05;
/// 30 dB.
const MAX_GAIN: f32 = 31.6;

/// The loudest frames so far, loudest first.
#[derive(Default, Clone, Copy)]
struct Loudest([f32; REACHED]);

impl Loudest {
    fn add(&mut self, energy: f32) {
        let at = self.0.partition_point(|known| *known >= energy);
        if at < REACHED {
            self.0[at..].rotate_right(1);
            self.0[at] = energy;
        }
    }

    fn level(&self) -> f32 {
        self.0[REACHED - 1]
    }
}

fn mean(pcm: &[f32]) -> f32 {
    pcm.iter().sum::<f32>() / pcm.len().max(1) as f32
}

/// Without the constant offset some microphones have.
fn energy(frame: &[f32]) -> f32 {
    let mean = mean(frame);
    frame.iter().map(|s| (s - mean).powi(2)).sum::<f32>() / frame.len() as f32
}

fn gain(level: f32) -> f32 {
    if level < NOISE {
        1.0
    } else {
        (TARGET / level).sqrt().clamp(1.0, MAX_GAIN)
    }
}

fn amplify(pcm: &[f32], offset: f32, gain: f32) -> impl Iterator<Item = f32> {
    pcm.iter()
        .map(move |s| ((s - offset) * gain).clamp(-1.0, 1.0))
}

/// The same 16 kHz speech, louder if it is quiet.
pub fn raise_quiet(pcm: &[f32]) -> Cow<'_, [f32]> {
    let mut loudest = Loudest::default();
    for frame in pcm.as_chunks::<FRAME>().0 {
        loudest.add(energy(frame));
    }
    let level = loudest.level();
    if (NOISE..NORMAL).contains(&level) {
        Cow::Owned(amplify(pcm, mean(pcm), gain(level)).collect())
    } else {
        Cow::Borrowed(pcm)
    }
}

/// Keeps a stream at an even loudness as it comes, for finding speech in it. The gain falls smoothly
/// when somebody speaks up: after a sudden drop the speech would pass for silence. The result does
/// not depend on how the stream is cut.
pub struct Leveler {
    frame: Vec<f32>,
    frames: usize,
    block: Loudest,
    blocks: VecDeque<f32>,
    offset: f32,
    gain: f32,
}

impl Default for Leveler {
    fn default() -> Self {
        Self {
            frame: Vec::with_capacity(FRAME),
            frames: 0,
            block: Loudest::default(),
            blocks: VecDeque::with_capacity(MEMORY + 1),
            offset: 0.0,
            gain: 1.0,
        }
    }
}

impl Leveler {
    pub fn push(&mut self, mut pcm: &[f32]) -> Vec<f32> {
        let mut out = Vec::with_capacity(pcm.len());
        while !pcm.is_empty() {
            let (now, later) = pcm.split_at(pcm.len().min(FRAME - self.frame.len()));
            out.extend(amplify(now, self.offset, self.gain));
            self.frame.extend_from_slice(now);
            if self.frame.len() == FRAME {
                self.close_frame();
            }
            pcm = later;
        }
        out
    }

    fn close_frame(&mut self) {
        self.block.add(energy(&self.frame));
        self.offset += (mean(&self.frame) - self.offset) * OFFSET_PACE;
        self.frame.clear();
        self.frames += 1;
        let level = self
            .blocks
            .iter()
            .copied()
            .fold(self.block.level(), f32::max);
        self.gain = gain(level);
        if self.frames == BLOCK_FRAMES {
            self.frames = 0;
            self.blocks
                .push_back(std::mem::take(&mut self.block).level());
            if self.blocks.len() > MEMORY {
                self.blocks.pop_front();
            }
        }
    }
}
