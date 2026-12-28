//! The short tones that say listening has begun or ended.

use std::f32::consts::TAU;
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use yc_core::{Error, Result};

const NOTE: f32 = 0.085;
const LENGTH: f32 = 0.24;
const VOLUME: f32 = 0.11;
const ATTACK: f32 = 0.004;
/// The device plays what is in its buffer after the last sample was written.
const DRAIN: Duration = Duration::from_millis(400);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chime {
    Start,
    End,
}

impl Chime {
    fn notes(self) -> [f32; 2] {
        match self {
            Self::Start => [587.33, 880.0],
            Self::End => [880.0, 587.33],
        }
    }

    fn sample(self, at: f32) -> f32 {
        let tone = |pitch: f32, from: f32| {
            let since = at - from;
            if since < 0.0 {
                return 0.0;
            }
            let shape = (since / ATTACK).min(1.0) * (-since * 26.0).exp();
            ((since * pitch * TAU).sin() + 0.18 * (since * pitch * 2.0 * TAU).sin()) * shape
        };
        let [first, second] = self.notes();
        let fade = ((LENGTH - at) / 0.03).clamp(0.0, 1.0);
        (tone(first, 0.0) + tone(second, NOTE)) * fade * VOLUME
    }

    /// Plays on the default output without waiting for the end.
    pub fn play(self) {
        let spawned = thread::Builder::new()
            .name("yc-chime".into())
            .spawn(move || {
                if let Err(error) = self.play_through() {
                    tracing::debug!("no chime: {error}");
                }
            });
        if let Err(error) = spawned {
            tracing::debug!("no chime: {error}");
        }
    }

    fn play_through(self) -> Result<()> {
        let device = |error: cpal::Error| Error::Device(error.to_string());
        let output = cpal::default_host()
            .default_output_device()
            .ok_or_else(|| Error::Device("no output".into()))?;
        let supported = output.default_output_config().map_err(device)?;
        if supported.sample_format() != cpal::SampleFormat::F32 {
            return Err(Error::Device("the output takes no f32".into()));
        }
        let config: cpal::StreamConfig = supported.into();
        let channels = usize::from(config.channels).max(1);
        let step = 1.0 / config.sample_rate as f32;
        let mut frame = 0u32;
        let stream = output
            .build_output_stream::<f32, _, _>(
                config,
                move |data: &mut [f32], _| {
                    for out in data.chunks_mut(channels) {
                        out.fill(self.sample(frame as f32 * step));
                        frame = frame.saturating_add(1);
                    }
                },
                |error| tracing::debug!("chime: {error}"),
                None,
            )
            .map_err(device)?;
        stream.play().map_err(device)?;
        thread::sleep(Duration::from_secs_f32(LENGTH) + DRAIN);
        Ok(())
    }
}
