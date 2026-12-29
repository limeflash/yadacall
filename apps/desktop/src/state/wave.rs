use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use rune::Live;

const FRAME: Duration = Duration::from_millis(33);
/// How often a wave nobody sees looks whether it is seen again.
const UNSEEN: Duration = Duration::from_millis(500);
const EASE: f32 = 0.16;
const SMOOTHING: f32 = 0.4;

/// The sound waves of dictation; they move without rebuilding any view.
#[derive(Clone)]
pub struct Wave {
    /// Phase in seconds, how much it listens, loudness.
    pub live: Live<[f32; 4]>,
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    running: AtomicBool,
    /// The screen with the wave is open.
    shown: AtomicBool,
    listening: AtomicBool,
    loudness: AtomicU32,
}

impl Default for Wave {
    fn default() -> Self {
        Self {
            live: Live::new([0.0; 4]),
            shared: Arc::default(),
        }
    }
}

impl Wave {
    pub fn hear(&self, level: f32) {
        self.shared
            .loudness
            .store(level.to_bits(), Ordering::Relaxed);
    }

    /// Says when to move. Returns the motion to spawn when it is not running yet.
    pub fn follow(
        &self,
        shown: bool,
        listening: bool,
        visible: impl Fn() -> bool + Send + 'static,
    ) -> Option<impl Future<Output = ()> + Send + 'static> {
        self.shared.shown.store(shown, Ordering::Relaxed);
        self.shared.listening.store(listening, Ordering::Relaxed);
        if !listening {
            self.hear(0.0);
        }
        let idle = (shown || listening) && !self.shared.running.swap(true, Ordering::AcqRel);
        idle.then(|| self.clone().run(visible))
    }

    async fn run(self, visible: impl Fn() -> bool + Send) {
        let started = Instant::now();
        let first = self.live.get();
        let (mut open, mut loudness) = (first[1], first[2]);
        loop {
            let listening = self.shared.listening.load(Ordering::Relaxed);
            let settled = !listening && open < 0.01;
            if settled && !self.shared.shown.load(Ordering::Relaxed) {
                break;
            }
            if settled && !visible() {
                tokio::time::sleep(UNSEEN).await;
                continue;
            }
            let target = f32::from_bits(self.shared.loudness.load(Ordering::Relaxed));
            open += (f32::from(u8::from(listening)) - open) * EASE;
            loudness += (target - loudness) * SMOOTHING;
            let phase = first[0] + started.elapsed().as_secs_f32();
            self.live.set([phase, open, loudness, 0.0]);
            tokio::time::sleep(FRAME).await;
        }
        self.shared.running.store(false, Ordering::Release);
    }
}
