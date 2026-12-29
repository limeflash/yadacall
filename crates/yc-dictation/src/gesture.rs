use std::time::{Duration, Instant};

/// A press shorter than this is a tap.
const TAP: Duration = Duration::from_millis(300);
/// How soon the second tap has to follow.
const SECOND_TAP: Duration = Duration::from_millis(350);
/// A modifier starts most shortcuts, so the microphone waits this long for another key.
const LONE_DELAY: Duration = Duration::from_millis(100);
const SHOW_AFTER: Duration = Duration::from_millis(180);
/// Another key pressed later than this does not end the dictation.
const SHORTCUT: Duration = Duration::from_millis(1000);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Press {
    /// Listens while the key is held; two quick presses keep it listening.
    #[default]
    Hold,
    /// One press starts, the next one ends.
    Toggle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Down,
    Up,
    /// Another key or a mouse button, so the modifier belongs to a shortcut.
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Turn the microphone on without telling anyone yet.
    Open,
    Show,
    /// Keep listening without the key; turns the microphone on if needed.
    HandsFree,
    Finish,
    /// It was a tap or a shortcut: forget what was heard.
    Drop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    Down {
        since: Instant,
        open: bool,
        shown: bool,
    },
    Tapped {
        until: Instant,
    },
    /// Hands-free; `pressed` is the press that may end it.
    Free {
        pressed: Option<Instant>,
    },
    /// Nothing until the key is up.
    Spent,
}

/// Tells a held key, a double tap and a shortcut apart.
pub struct Gesture {
    press: Press,
    lone: bool,
    state: State,
}

impl Gesture {
    pub fn new(press: Press, lone: bool) -> Self {
        Self {
            press,
            lone,
            state: State::Idle,
        }
    }

    pub fn reset(&mut self) {
        self.state = State::Idle;
    }

    pub fn free(&mut self) {
        self.state = State::Free { pressed: None };
    }

    pub fn on_key(&mut self, key: Key, at: Instant) -> Option<Action> {
        let toggle = self.press == Press::Toggle;
        match (self.state, key) {
            (State::Idle, Key::Down) if toggle && !self.lone => {
                self.state = State::Free { pressed: None };
                Some(Action::HandsFree)
            }
            (State::Idle, Key::Down) => {
                self.state = State::Down {
                    since: at,
                    open: !self.lone,
                    shown: false,
                };
                (!self.lone).then_some(Action::Open)
            }
            (State::Down { since, .. }, Key::Up) if toggle => {
                if at - since < TAP + SECOND_TAP {
                    self.state = State::Free { pressed: None };
                    Some(Action::HandsFree)
                } else {
                    self.state = State::Idle;
                    None
                }
            }
            (State::Down { since, .. }, Key::Up) if at - since < TAP => {
                self.state = State::Tapped {
                    until: at + SECOND_TAP,
                };
                None
            }
            (State::Down { .. }, Key::Up) => {
                self.state = State::Idle;
                Some(Action::Finish)
            }
            (State::Down { since, .. }, Key::Other) if at - since < SHORTCUT => {
                self.state = State::Spent;
                Some(Action::Drop)
            }
            (State::Tapped { .. }, Key::Down) => {
                self.state = State::Free { pressed: None };
                Some(Action::HandsFree)
            }
            (State::Tapped { .. }, Key::Other) => {
                self.state = State::Idle;
                Some(Action::Drop)
            }
            (State::Free { pressed: None }, Key::Down) if self.lone => {
                self.state = State::Free { pressed: Some(at) };
                None
            }
            (State::Free { pressed: None }, Key::Down) => {
                self.state = State::Spent;
                Some(Action::Finish)
            }
            (State::Free { pressed: Some(_) }, Key::Up) => {
                self.state = State::Idle;
                Some(Action::Finish)
            }
            (State::Free { .. }, Key::Other) => {
                self.state = State::Free { pressed: None };
                None
            }
            (State::Spent, Key::Up) => {
                self.state = State::Idle;
                None
            }
            _ => None,
        }
    }

    /// Something that happens by itself after a while.
    pub fn on_time(&mut self, now: Instant) -> Option<Action> {
        if self.deadline().is_none_or(|deadline| now < deadline) {
            return None;
        }
        match &mut self.state {
            State::Down {
                open: open @ false, ..
            } => {
                *open = true;
                Some(Action::Open)
            }
            State::Down { shown, .. } => {
                *shown = true;
                Some(Action::Show)
            }
            State::Tapped { .. } => {
                self.state = State::Idle;
                Some(Action::Drop)
            }
            State::Idle | State::Free { .. } | State::Spent => None,
        }
    }

    pub fn deadline(&self) -> Option<Instant> {
        match self.state {
            State::Down { .. } if self.press == Press::Toggle => None,
            State::Down {
                since, open: false, ..
            } => Some(since + LONE_DELAY),
            State::Down {
                since,
                shown: false,
                ..
            } => Some(since + SHOW_AFTER),
            State::Tapped { until } => Some(until),
            _ => None,
        }
    }
}
