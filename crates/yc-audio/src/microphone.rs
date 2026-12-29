//! A microphone for short takes: opens at once, follows no device changes, writes nothing to disk.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use rtrb::{Consumer, RingBuffer};
use yc_core::Result;

use crate::capture::cpal_backend::{CpalBackend, Source};
use crate::config::DeviceSel;
use crate::resample::Resampler16k;
use crate::supervisor::{Backend, RING_SAMPLES, Sink, StreamShared};

/// An open microphone; dropping it lets the device go.
pub struct Microphone {
    samples: Consumer<f32>,
    shared: Arc<StreamShared>,
    resampler: Resampler16k,
    native: Vec<f32>,
    device: String,
    _stream: cpal::Stream,
}

impl Microphone {
    pub fn open(device: DeviceSel, prefer_builtin: bool) -> Result<Self> {
        let (producer, samples) = RingBuffer::new(RING_SAMPLES);
        let shared = Arc::new(StreamShared::default());
        let sink = Sink::new(producer, Arc::clone(&shared));
        let (stream, info) = CpalBackend::new(Source::Input(device), prefer_builtin).open(sink)?;
        Ok(Self {
            samples,
            shared,
            resampler: Resampler16k::new(info.sample_rate)?,
            native: Vec::new(),
            device: info.device,
            _stream: stream,
        })
    }

    pub fn device(&self) -> &str {
        &self.device
    }

    /// Whether the device went away.
    pub fn failed(&self) -> bool {
        self.shared.failed.load(Ordering::Relaxed)
    }

    /// Appends what was heard since the last call, 16 kHz mono.
    pub fn read(&mut self, out: &mut Vec<f32>) -> Result<()> {
        let ready = self.samples.slots();
        self.native.clear();
        if let Ok(chunk) = self.samples.read_chunk(ready) {
            self.native.extend(chunk);
        }
        self.resampler.process(&self.native, out)
    }

    /// Appends the rest once nothing more is needed from the device.
    pub fn finish(mut self, out: &mut Vec<f32>) -> Result<()> {
        self.read(out)?;
        self.resampler.flush(out)
    }
}
