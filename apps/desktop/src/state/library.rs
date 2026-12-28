use yc_app::api::{MeetingListItem, PendingRecovery, TaskItem};
use yc_core::meeting::{MeetingId, MeetingStatus};

use super::State;

const RECORDINGS: &[&str] = &[
    "wav", "mp3", "m4a", "aac", "flac", "ogg", "opus", "mp4", "mov", "mkv", "webm",
];

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum LibraryView {
    #[default]
    All,
    Tasks,
}

#[derive(Default)]
pub struct Library {
    pub view: LibraryView,
    pub meetings: Vec<MeetingListItem>,
    pub tasks: Vec<TaskItem>,
    pub loaded: bool,
    /// Recordings that never became calls; their sound is still on disk.
    pub unfinished: Vec<PendingRecovery>,
    /// The unfinished recording the user is asked about before it is deleted.
    pub discarding: Option<MeetingId>,
}

impl Library {
    /// A transcript or a summary is being made.
    pub fn is_working(&self) -> bool {
        self.meetings
            .iter()
            .any(|m| matches!(m.status, MeetingStatus::Processing { .. }))
    }

    pub fn open_tasks(&self) -> usize {
        self.tasks.iter().filter(|t| !t.done).count()
    }
}

impl State {
    pub fn refresh_library(&mut self) {
        self.request(
            |api| async move { api.backend.list_meetings(None, false).await },
            |s, meetings, tx| {
                s.library.meetings = meetings;
                s.follow_desk();
                if !std::mem::replace(&mut s.library.loaded, true) {
                    tx.instant();
                }
            },
        );
        self.refresh_tasks();
        self.refresh_unfinished();
    }

    fn refresh_unfinished(&mut self) {
        self.request(
            |api| async move { api.backend.list_recoveries().await },
            |s, unfinished, _| s.library.unfinished = unfinished,
        );
    }

    pub fn restore_recording(&mut self, id: MeetingId) {
        self.library.unfinished.retain(|r| r.id != id);
        self.request(
            move |api| async move { Ok(api.backend.recover_recording(&id.to_string()).await) },
            |s, restored, _| {
                match restored {
                    Ok(()) => s.say(s.tr(
                        "Восстанавливаю, звонок появится в списке",
                        "Restoring, the call will appear in the list",
                    )),
                    Err(error) => s.fail(&error),
                }
                s.refresh_library();
            },
        );
    }

    pub fn discard_recording(&mut self) {
        let Some(id) = self.library.discarding.take() else {
            return;
        };
        self.library.unfinished.retain(|r| r.id != id);
        self.request(
            move |api| async move { Ok(api.backend.discard_recording(&id.to_string()).await) },
            |s, discarded, _| {
                if let Err(error) = discarded {
                    s.fail(&error);
                }
                s.refresh_unfinished();
            },
        );
    }

    pub fn refresh_tasks(&mut self) {
        self.request(
            |api| async move { api.backend.list_tasks(false).await },
            |s, tasks, _| s.library.tasks = tasks,
        );
    }

    pub fn toggle_task(&mut self, meeting_id: &str, index: usize) {
        let Some(task) = self
            .library
            .tasks
            .iter_mut()
            .find(|t| t.index == index && t.meeting_id == meeting_id)
        else {
            return;
        };
        task.done = !task.done;
        let (id, done) = (meeting_id.to_owned(), task.done);
        self.request(
            move |api| async move { api.backend.set_task_done(&id, index, done).await },
            |_, (), _| {},
        );
    }
}

impl State {
    pub fn import_recordings(&mut self, tx: &mut rune::Tx) {
        let title = match self.settings.ui_language {
            yc_app::api::UiLanguage::Ru => "Выбери записи",
            yc_app::api::UiLanguage::En => "Choose recordings",
        };
        let options = rune::FileDialogOptions {
            title: title.into(),
            ..Default::default()
        }
        .filter("Audio & video", RECORDINGS);
        tx.open_files(options, |s: &mut State, chosen, _| match chosen {
            Ok(Some(paths)) => s.import_files(paths),
            Ok(None) => {}
            Err(error) => tracing::warn!(%error, "file dialog failed"),
        });
    }

    pub fn import_files(&mut self, paths: Vec<std::path::PathBuf>) {
        let paths = paths
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        self.request(
            |api| async move { api.backend.import_audio(paths).await },
            |s, _, _| s.refresh_library(),
        );
    }
}
