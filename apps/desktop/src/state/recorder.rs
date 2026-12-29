use std::collections::VecDeque;
use std::time::{Duration, Instant};

use rune::{TextEdit, Tx};
use rune_headless::SelectState;
use yc_app::api::{
    InputDevice, PermissionKind, PermissionState, RecorderPhase, RecorderSnapshot,
    RecorderStartOptions,
};
use yc_app::integrations::JoinOutcome;
use yc_app::permissions::{open_system_settings, request_system_audio, system_audio_state};
use yc_core::meeting::MeetingStatus;
use yc_core::meeting::TrackKind;
use yc_core::transcript::{SPEAKER_ME, Segment};

use super::State;
use super::clock::Clock;
use super::updates::Update;
use crate::format;
use crate::screens::Route;

const LIVE_LINES: usize = 3;

pub struct Recorder {
    pub snapshot: RecorderSnapshot,
    pub clock: Clock,
    pub title: TextEdit,
    pub note: TextEdit,
    pub marks: Vec<Mark>,
    pub live: VecDeque<Line>,
    /// The other side has been silent for a while.
    pub call_is_silent: bool,
    pub finished: Option<Finished>,
    pub devices: Vec<InputDevice>,
    pub device: Option<String>,
    pub device_menu: SelectState,
    pub tip_hidden: bool,
    read_at: Instant,
    starting: bool,
    /// Told to stop, still running.
    stopping: bool,
    /// Stopped recordings whose transcripts are not saved yet; the next one may start meanwhile.
    saving: usize,
    /// The app closes as soon as the recording is saved.
    quitting: bool,
}

pub struct Mark {
    pub at: Duration,
    pub label: Option<String>,
}

pub struct Line {
    pub mine: bool,
    pub text: String,
}

/// The recording that has just ended, while its transcript is being made.
pub struct Finished {
    pub id: String,
    pub name: String,
    /// The name with how long it was.
    pub title: String,
    pub words: Vec<String>,
    pub status: MeetingStatus,
}

impl Default for Recorder {
    fn default() -> Self {
        Self {
            snapshot: RecorderSnapshot::default(),
            clock: Clock::default(),
            title: TextEdit::default(),
            note: TextEdit::default(),
            marks: Vec::new(),
            live: VecDeque::new(),
            call_is_silent: false,
            finished: None,
            devices: Vec::new(),
            device: None,
            device_menu: SelectState::new(),
            tip_hidden: false,
            read_at: Instant::now(),
            starting: false,
            stopping: false,
            saving: 0,
            quitting: false,
        }
    }
}

impl Recorder {
    /// A recording runs, starts or is being saved: the app must not go away.
    pub fn is_busy(&self) -> bool {
        self.is_active() || self.starting || self.saving > 0
    }

    pub fn is_active(&self) -> bool {
        self.snapshot.phase != RecorderPhase::Idle
    }

    pub fn is_paused(&self) -> bool {
        self.snapshot.phase == RecorderPhase::Paused
    }

    pub fn elapsed(&self) -> Duration {
        let read = Duration::from_millis(self.snapshot.elapsed_ms);
        match self.snapshot.phase {
            RecorderPhase::Recording => read + self.read_at.elapsed(),
            _ => read,
        }
    }

    pub fn hear(&mut self, segment: &Segment) {
        if segment.track == TrackKind::System {
            self.call_is_silent = false;
        }
        let text = segment.text.trim();
        if text.is_empty() {
            return;
        }
        if self.live.len() == LIVE_LINES {
            self.live.pop_front();
        }
        self.live.push_back(Line {
            mine: segment.speaker == SPEAKER_ME,
            text: text.to_owned(),
        });
    }
}

impl State {
    pub fn set_recorder(&mut self, snapshot: RecorderSnapshot) {
        let was_active = self.recorder.is_active();
        // The start is announced before the snapshot that carries the name.
        let named = self.recorder.snapshot.title.is_none() && snapshot.title.is_some();
        self.recorder.snapshot = snapshot;
        self.recorder.read_at = Instant::now();
        let elapsed = self.recorder.elapsed();
        match self.recorder.snapshot.phase {
            RecorderPhase::Recording => {
                self.meters.rest(1.0);
                let ticking = self.recorder.clock.run_from(elapsed);
                if let Some(services) = self.services.as_ref().filter(|_| !rune::is_headless()) {
                    services.spawn(ticking);
                }
            }
            RecorderPhase::Paused => {
                self.meters.rest(0.4);
                self.recorder.clock.show(elapsed);
            }
            RecorderPhase::Idle => {
                self.meters.rest(0.0);
                self.recorder.stopping = false;
                self.recorder.clock.show(Duration::ZERO);
            }
        }
        if self.recorder.is_active() && !was_active {
            self.recorder.finished = None;
            self.recorder.marks.clear();
            self.recorder.live.clear();
            self.recorder.call_is_silent = false;
            self.recorder.title = TextEdit::default();
            self.desk.unrecorded_until = None;
        }
        if named {
            let title = self.recorder.snapshot.title.clone().unwrap_or_default();
            self.recorder.title = TextEdit::new(title);
        }
        self.follow_desk();
    }

    pub fn refresh_recorder(&mut self) {
        self.request(
            |api| async move { api.backend.recorder_state().await },
            |s, snapshot, _| s.set_recorder(snapshot),
        );
    }

    pub fn open_recording(&mut self) {
        self.go(Route::Recording);
        self.refresh_devices();
    }

    pub fn refresh_devices(&mut self) {
        self.request(
            |api| async move { api.backend.list_input_devices().await },
            |s, devices, _| s.recorder.devices = devices,
        );
    }

    /// The microphone picked for this recording, else the one from the settings.
    pub(super) fn microphone(&self) -> Option<String> {
        self.recorder
            .device
            .clone()
            .or_else(|| self.settings.mic_device.clone())
    }

    pub fn start_from_form(&mut self) {
        let title = self.recorder.title.text.trim().to_owned();
        self.start_recording(RecorderStartOptions {
            title: (!title.is_empty()).then_some(title),
            mic_device: self.microphone(),
            ..Default::default()
        });
    }

    pub fn start_recording(&mut self, options: RecorderStartOptions) {
        self.record(options, None);
    }

    /// `event` is the calendar event the recording belongs to.
    fn record(&mut self, options: RecorderStartOptions, event: Option<String>) {
        if self.recorder.starting || self.recorder.quitting {
            return;
        }
        if self.updates.now == Update::Installing {
            return self.say(self.tr(
                "Обновляюсь, запись начнётся после перезапуска",
                "Updating; record after the restart",
            ));
        }
        self.recorder.starting = true;
        self.request(
            move |api| async move { Ok(api.backend.recorder_start(options).await) },
            move |s, started, tx| {
                s.recorder.starting = false;
                let snapshot = match started {
                    Ok(snapshot) => snapshot,
                    Err(error) => {
                        s.warn(&error);
                        return s.quit_if_asked(tx);
                    }
                };
                if let (Some(services), Some(event), Some(id)) =
                    (&s.services, &event, &snapshot.meeting_id)
                {
                    services.note_meeting(event, id);
                }
                s.set_recorder(snapshot);
                if s.recorder.quitting {
                    return s.stop_recording();
                }
                s.go(Route::Recording);
                s.refresh_library();
                s.check_call_sound();
            },
        );
    }

    /// Without the permission macOS gives silence in place of the other side, and no error.
    fn check_call_sound(&mut self) {
        let allowed = system_audio_state();
        tracing::info!(?allowed, "system audio");
        match allowed {
            Some(PermissionState::NotDetermined) => request_system_audio(),
            Some(PermissionState::Denied) => self.offer(
                self.tr(
                    "macOS не даёт YadaCall слышать собеседников",
                    "macOS does not let YadaCall hear the other side",
                ),
                self.tr("Разрешить", "Allow"),
                |_, _| open_system_settings(PermissionKind::SystemAudio),
            ),
            _ => {}
        }
    }

    /// Opens a call's link and starts recording it when the calendar policy says so.
    pub fn join_call(&mut self, outcome: JoinOutcome, tx: &mut Tx) {
        if let Some(url) = &outcome.meet_url
            && let Err(error) = tx.open_url(url)
        {
            tracing::warn!(%error, "could not open the call");
        }
        if outcome.record && !self.recorder.is_active() {
            let options = RecorderStartOptions {
                title: Some(outcome.title),
                expected_speakers: outcome.expected_speakers,
                mic_device: self.microphone(),
                participant_hints: outcome.participants,
            };
            self.record(options, outcome.event_id);
        } else if !outcome.record {
            self.desk.unrecorded_until = Some(outcome.ends_at);
            self.follow_desk();
        }
    }

    /// The shortcut starts a recording or ends the one that runs.
    pub fn toggle_recording(&mut self) {
        if self.recorder.is_active() {
            self.stop_recording();
        } else {
            self.start_recording(RecorderStartOptions {
                mic_device: self.microphone(),
                ..Default::default()
            });
        }
    }

    pub fn toggle_pause(&mut self) {
        let paused = self.recorder.is_paused();
        self.request(
            move |api| async move {
                if paused {
                    api.backend.recorder_resume().await
                } else {
                    api.backend.recorder_pause().await
                }
            },
            |_, (), _| {},
        );
    }

    /// Ends the recording. A name typed during the call is applied to the saved meeting.
    pub fn stop_recording(&mut self) {
        if self.recorder.stopping {
            return;
        }
        self.recorder.stopping = true;
        self.recorder.saving += 1;
        let stopped_id = self.recorder.snapshot.meeting_id.clone();
        let started_as = self.recorder.snapshot.title.clone().unwrap_or_default();
        let title = self.recorder.title.text.trim().to_owned();
        let shown = [&title, &started_as]
            .into_iter()
            .find(|name| !name.is_empty())
            .cloned();
        let shown = shown.unwrap_or_else(|| self.tr("Звонок", "Call").to_owned());
        let summary = format!("{shown} · {}", format::clock(self.recorder.elapsed()));
        let new_title = (!title.is_empty() && title != started_as).then_some(title);
        let words = self
            .recorder
            .live
            .iter()
            .flat_map(|line| line.text.split_whitespace())
            .map(str::to_owned)
            .collect();
        self.request(
            move |api| async move {
                let stopped = api.backend.recorder_stop().await;
                if let (Ok(id), Some(title)) = (&stopped, new_title)
                    && let Err(error) = api.backend.rename_meeting(id, &title).await
                {
                    tracing::warn!(%error, "could not name the meeting");
                }
                Ok(stopped)
            },
            move |s, stopped, tx| {
                s.recorder.saving -= 1;
                if s.recorder.snapshot.meeting_id == stopped_id {
                    s.set_recorder(RecorderSnapshot::default());
                }
                s.quit_if_asked(tx);
                s.refresh_library();
                let id = match stopped {
                    Ok(id) => id,
                    Err(error) => return s.fail(&error),
                };
                if s.recorder.is_active() {
                    return;
                }
                s.recorder.title = TextEdit::default();
                s.recorder.note = TextEdit::default();
                let status = s
                    .library
                    .meetings
                    .iter()
                    .find(|m| m.id == id)
                    .map(|m| m.status.clone())
                    .filter(|status| !matches!(status, MeetingStatus::Recording))
                    .unwrap_or(MeetingStatus::Processing {
                        stage: yc_core::meeting::Stage::Transcribe,
                        progress: 0.0,
                    });
                s.recorder.finished = Some(Finished {
                    id,
                    name: shown,
                    title: summary,
                    words,
                    status,
                });
            },
        );
    }

    /// A recording is finished properly before the app goes away.
    pub fn may_quit(&mut self) -> bool {
        if !self.recorder.is_busy() || self.services.is_none() {
            return true;
        }
        self.recorder.quitting = true;
        self.say(self.tr(
            "Сохраняю запись и закрываюсь",
            "Saving the recording, then closing",
        ));
        if self.recorder.is_active() {
            self.stop_recording();
        }
        false
    }

    fn quit_if_asked(&self, tx: &mut Tx) {
        if self.recorder.quitting && !self.recorder.is_busy() {
            tx.quit();
        }
    }

    pub fn add_bookmark(&mut self) {
        let note = self.recorder.note.text.trim().to_owned();
        let label = (!note.is_empty()).then_some(note);
        self.recorder.note = TextEdit::default();
        self.request(
            move |api| async move { api.backend.recorder_bookmark(label).await },
            |s, mark, _| {
                s.recorder.marks.push(Mark {
                    at: Duration::from_millis(mark.at_ms),
                    label: mark.label,
                });
            },
        );
    }
}

impl Finished {
    pub fn is_processing(&self) -> bool {
        matches!(self.status, MeetingStatus::Processing { .. })
    }

    pub fn progress(&self) -> f32 {
        match self.status {
            MeetingStatus::Processing { progress, .. } => progress.clamp(0.0, 1.0),
            _ => 1.0,
        }
    }
}
