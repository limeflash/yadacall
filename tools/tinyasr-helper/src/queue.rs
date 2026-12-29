use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Receiver;

use crate::protocol::{Load, Open, Request};

pub enum Step {
    Audio(Vec<f32>),
    End,
    Cancel,
}

pub enum Task {
    Load(Load),
    Open(Open),
}

/// Requests read ahead of the recogniser, so a slow model never holds up the writer of the audio.
pub struct Queue {
    requests: Receiver<Request>,
    waiting: RefCell<VecDeque<Request>>,
    cancels: Arc<AtomicU64>,
    seen: std::cell::Cell<u64>,
}

impl Queue {
    pub fn new(requests: Receiver<Request>, cancels: Arc<AtomicU64>) -> Self {
        Self {
            requests,
            waiting: RefCell::default(),
            cancels,
            seen: std::cell::Cell::new(0),
        }
    }

    fn receive(&self) -> Option<Request> {
        let next = self.waiting.borrow_mut().pop_front();
        let request = next.or_else(|| self.requests.recv().ok())?;
        if matches!(request, Request::Cancel) {
            self.seen.set(self.seen.get() + 1);
        }
        Some(request)
    }

    /// Waits for something to do between recognitions; what is left of an earlier one is skipped.
    pub fn task(&self) -> Option<Task> {
        loop {
            match self.receive()? {
                Request::Load(load) => return Some(Task::Load(load)),
                Request::Open(open) => return Some(Task::Open(open)),
                Request::Audio(_) | Request::End | Request::Cancel => {}
            }
        }
    }

    /// The next step of the running recognition, with all the audio that has piled up in one piece.
    pub fn next(&self) -> Step {
        loop {
            match self.receive() {
                Some(Request::Audio(mut pcm)) => {
                    while let Ok(request) = self.requests.try_recv() {
                        match request {
                            Request::Audio(more) if self.waiting.borrow().is_empty() => {
                                pcm.extend(more);
                            }
                            other => {
                                self.waiting.borrow_mut().push_back(other);
                                break;
                            }
                        }
                    }
                    if self.cancelled() {
                        continue;
                    }
                    return Step::Audio(pcm);
                }
                Some(Request::End) => return Step::End,
                Some(Request::Cancel) | None => return Step::Cancel,
                Some(Request::Load(_) | Request::Open(_)) => {}
            }
        }
    }

    pub fn cancelled(&self) -> bool {
        self.cancels.load(Ordering::Acquire) > self.seen.get()
    }
}
