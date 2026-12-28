use rune::Tx;
use yc_app::api::{ModelDownload, RecorderPhase, RecorderSnapshot};
use yc_app::messages::friendly_status;
use yc_core::events::{EngineEvent, RecorderState};
use yc_core::meeting::MeetingStatus;
use yc_core::meeting::TrackKind;

use super::State;

impl State {
    /// Returns whether anything on screen changed.
    pub fn on_engine_event(&mut self, event: EngineEvent, _: &mut Tx) -> bool {
        match event {
            EngineEvent::Recorder {
                meeting,
                state,
                elapsed_ms,
            } => {
                let meeting = meeting.to_string();
                let is_older = self
                    .recorder
                    .snapshot
                    .meeting_id
                    .as_ref()
                    .is_some_and(|current| *current != meeting);
                let phase = match state {
                    RecorderState::Recording => RecorderPhase::Recording,
                    RecorderState::Paused => RecorderPhase::Paused,
                    RecorderState::Stopped | RecorderState::Cancelled => {
                        if !is_older {
                            self.set_recorder(RecorderSnapshot::default());
                        }
                        self.refresh_library();
                        return true;
                    }
                };
                let mut snapshot = self.recorder.snapshot.clone();
                snapshot.phase = phase;
                snapshot.meeting_id = Some(meeting);
                snapshot.elapsed_ms = elapsed_ms;
                self.set_recorder(snapshot);
                true
            }
            EngineEvent::Status { meeting, status } => {
                let id = meeting.to_string();
                let finished =
                    matches!(status, MeetingStatus::Ready | MeetingStatus::Failed { .. });
                let was_working =
                    self.library.meetings.iter().any(|m| {
                        m.id == id && matches!(m.status, MeetingStatus::Processing { .. })
                    });
                if finished && was_working {
                    self.announce(id.clone(), &status);
                }
                if let Some(done) = self.recorder.finished.as_mut().filter(|f| f.id == id) {
                    done.status = friendly_status(status.clone());
                }
                let listed = self.library.meetings.iter_mut().find(|m| m.id == id);
                let known = listed.is_some();
                if let Some(item) = listed {
                    item.status = friendly_status(status);
                }
                if finished || !known {
                    self.refresh_library();
                }
                if self.meeting.id == id && finished {
                    self.reload_meeting();
                }
                self.follow_desk();
                true
            }
            EngineEvent::LiveSegment { meeting, segment } => {
                let current = self.recorder.snapshot.meeting_id.as_deref();
                let is_ours = current == Some(meeting.to_string().as_str());
                if is_ours {
                    self.recorder.hear(&segment);
                }
                is_ours
            }
            EngineEvent::TrackSilent { track, .. } => {
                self.recorder.call_is_silent |= track == TrackKind::System;
                true
            }
            EngineEvent::Download {
                item,
                done_bytes,
                total_bytes,
                bytes_per_sec,
                state,
            } => {
                let left = total_bytes.saturating_sub(done_bytes);
                let download = ModelDownload {
                    state,
                    done_bytes,
                    total_bytes,
                    bytes_per_sec,
                    eta_secs: left.checked_div(bytes_per_sec),
                };
                self.on_download(item, download)
            }
            EngineEvent::Notice { message, .. } => {
                self.say(message);
                true
            }
            _ => false,
        }
    }
}
