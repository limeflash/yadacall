use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use rune::LiveText;

use crate::format;

/// The recording time on screen. It ticks by itself, without rebuilding any view.
#[derive(Clone)]
pub struct Clock {
    pub text: LiveText,
    run: Arc<AtomicU64>,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            text: LiveText::new(format::clock(Duration::ZERO)),
            run: Arc::default(),
        }
    }
}

impl Clock {
    pub fn show(&self, elapsed: Duration) {
        self.run.fetch_add(1, Ordering::Relaxed);
        self.text.set(format::clock(elapsed));
    }

    /// Counts on from `elapsed` until the next `show` or `run_from`.
    pub fn run_from(&self, elapsed: Duration) -> impl Future<Output = ()> + Send + 'static {
        self.show(elapsed);
        let clock = self.clone();
        let run = clock.run.load(Ordering::Relaxed);
        let started = Instant::now();
        async move {
            loop {
                let elapsed = elapsed + started.elapsed();
                let rest = Duration::from_nanos(1_000_000_000 - u64::from(elapsed.subsec_nanos()));
                tokio::time::sleep(rest).await;
                if clock.run.load(Ordering::Relaxed) != run {
                    return;
                }
                clock.text.set(format::clock(elapsed + rest));
            }
        }
    }
}
