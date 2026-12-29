use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use rune::Live;
use yc_core::events::Level;

const RIPPLES: usize = 8;
const RIPPLE_LIFE: f32 = 3.0;
const RIPPLE_GAP: f32 = 0.32;
const RIPPLE_THRESHOLD: f32 = 0.3;
const SMOOTHING: f32 = 0.35;
const GAZE: f32 = 13.0;
pub const BARS: usize = 4;

/// How loud each side is, updated about 25 times a second without rebuilding any view.
#[derive(Clone)]
pub struct Meters {
    /// Mic, call, phase in seconds, brightness.
    pub ring: Live<[f32; 4]>,
    /// (age, strength) pairs; a negative strength came from the call.
    pub ripples: [Live<[f32; 4]>; RIPPLES / 2],
    /// Phase in seconds, 1, loudness: what a row of bars is drawn from.
    pub wave: Live<[f32; 4]>,
    /// Where the orb looks: towards whoever is talking.
    pub gaze: Live<[f32; 2]>,
    pub mic: [Live<f32>; BARS],
    pub system: [Live<f32>; BARS],
    motion: Arc<Mutex<Motion>>,
}

struct Motion {
    started: Instant,
    drawn_at: f32,
    spawned_at: f32,
    next: usize,
    ripples: [[f32; 2]; RIPPLES],
    levels: [f32; 2],
}

impl Default for Meters {
    fn default() -> Self {
        let faded = [RIPPLE_LIFE, 0.0, RIPPLE_LIFE, 0.0];
        Self {
            ring: Live::new([0.0, 0.0, 0.0, 1.0]),
            ripples: std::array::from_fn(|_| Live::new(faded)),
            wave: Live::new([0.0, 1.0, 0.0, 0.0]),
            gaze: Live::new([0.0; 2]),
            mic: std::array::from_fn(|_| Live::new(0.0)),
            system: std::array::from_fn(|_| Live::new(0.0)),
            motion: Arc::new(Mutex::new(Motion {
                started: Instant::now(),
                drawn_at: 0.0,
                spawned_at: 0.0,
                next: 0,
                ripples: [[RIPPLE_LIFE, 0.0]; RIPPLES],
                levels: [0.0; 2],
            })),
        }
    }
}

impl Meters {
    pub fn set(&self, mic: Level, system: Level) {
        let mut motion = self.motion.lock().unwrap_or_else(PoisonError::into_inner);
        motion.advance([loudness(mic), loudness(system)]);
        let [mic, system] = motion.levels;
        show_level(&self.mic, mic);
        show_level(&self.system, system);
        self.gaze
            .set([((system - mic) * 1.5).clamp(-1.0, 1.0) * GAZE, 0.0]);
        self.ring.set([mic, system, motion.drawn_at, 1.0]);
        self.wave.set([motion.drawn_at, 1.0, mic.max(system), 0.0]);
        for (live, pair) in self.ripples.iter().zip(motion.ripples.as_chunks::<2>().0) {
            live.set([pair[0][0], pair[0][1], pair[1][0], pair[1][1]]);
        }
    }

    /// Falls silent and dims the ring: recording is paused or over.
    pub fn rest(&self, brightness: f32) {
        let mut motion = self.motion.lock().unwrap_or_else(PoisonError::into_inner);
        motion.levels = [0.0; 2];
        motion.ripples = [[RIPPLE_LIFE, 0.0]; RIPPLES];
        show_level(&self.mic, 0.0);
        show_level(&self.system, 0.0);
        self.gaze.set([0.0; 2]);
        self.ring.set([0.0, 0.0, motion.drawn_at, brightness]);
        self.wave.set([motion.drawn_at, 1.0, 0.0, 0.0]);
        for live in &self.ripples {
            live.set([RIPPLE_LIFE, 0.0, RIPPLE_LIFE, 0.0]);
        }
    }
}

impl Motion {
    fn advance(&mut self, target: [f32; 2]) {
        let now = self.started.elapsed().as_secs_f32();
        let step = now - self.drawn_at;
        self.drawn_at = now;
        for (level, target) in self.levels.iter_mut().zip(target) {
            *level += (target - *level) * SMOOTHING;
        }
        for ripple in &mut self.ripples {
            ripple[0] = (ripple[0] + step).min(RIPPLE_LIFE);
        }
        let [mic, system] = self.levels;
        let loudest = mic.max(system);
        if loudest > RIPPLE_THRESHOLD && now - self.spawned_at > RIPPLE_GAP {
            self.ripples[self.next] = [0.0, if mic >= system { loudest } else { -loudest }];
            self.next = (self.next + 1) % RIPPLES;
            self.spawned_at = now;
        }
    }
}

fn show_level(bars: &[Live<f32>; BARS], level: f32) {
    for (i, bar) in bars.iter().enumerate() {
        let lit = level > (i as f32 + 0.5) / BARS as f32;
        bar.set(if lit { 1.0 } else { 0.0 });
    }
}

fn loudness(level: Level) -> f32 {
    (level.rms * 6.0).clamp(0.0, 1.0).sqrt()
}
