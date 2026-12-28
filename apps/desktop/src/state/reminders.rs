//! Notifications about calls and what the user answers to them.

use rune::Tx;
use yc_app::api::{MeetingDetail, RecorderStartOptions, UiLanguage};
use yc_app::integrations::{AgendaEvent, IntegrationEvent};
use yc_app::messages::friendly;
use yc_core::Error;
use yc_core::meeting::MeetingStatus;
use yc_core::transcript::SPEAKER_ME;

use super::{SettingsTab, State};
use crate::format;
use crate::platform::notices::{Answer, Message, Notice, post};

impl State {
    pub(super) fn notify(&self, message: Message) {
        if let Some(services) = self.services.as_ref().filter(|_| !rune::is_headless()) {
            services.spawn_blocking(move || post(message));
        }
    }

    /// Returns whether anything on screen changed.
    pub fn on_integration_event(&mut self, event: IntegrationEvent, _: &mut Tx) -> bool {
        match event {
            IntegrationEvent::AgendaChanged => self.refresh_agenda(),
            IntegrationEvent::AddProgress { step } => {
                self.connections.sign_in_step(step);
                return true;
            }
            _ if !self.settings.calls => {}
            IntegrationEvent::ReminderDue {
                event,
                account_label,
                account_email,
                minutes_before,
            } => {
                let when = format::in_minutes(minutes_before, self.settings.ui_language);
                self.remind(event, &when, &account_label, &account_email);
            }
            IntegrationEvent::CallStarting {
                event,
                account_label,
                account_email,
            } => {
                let when = self.tr("Звонок начинается", "The call is starting");
                self.remind(event, when, &account_label, &account_email);
            }
            IntegrationEvent::CallDetected { call } => {
                let ask = self.tr("Записать его?", "Record it?");
                let body = match call
                    .url
                    .or(Some(call.title))
                    .filter(|about| !about.is_empty())
                {
                    Some(about) => format!("{ask}\n{}", about.trim_start_matches("https://")),
                    None => ask.to_owned(),
                };
                self.notify(Message {
                    notice: Notice::Detected(call.id),
                    title: format!(
                        "{} {}",
                        self.tr("Ты в звонке", "You are in a call on"),
                        call.platform
                    ),
                    body,
                    yes: Some(self.tr("Записать", "Record")),
                    no: Some(self.tr("Не сейчас", "Not now")),
                });
            }
            IntegrationEvent::CallOver => self.call_is_over(),
            IntegrationEvent::AuthExpired { email, .. } => {
                self.refresh_agenda();
                self.notify(Message {
                    notice: Notice::Account,
                    title: self
                        .tr("Нужно войти в Google снова", "Sign in to Google again")
                        .to_owned(),
                    body: email,
                    yes: Some(self.tr("Войти", "Sign in")),
                    no: None,
                });
            }
        }
        false
    }

    fn remind(&self, call: AgendaEvent, when: &str, label: &str, email: &str) {
        if self.recorder.is_active() && call.start <= self.now {
            return;
        }
        let account = [label, email]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>();
        let (title, about) = if cfg!(target_os = "macos") {
            (when.to_owned(), format!("{}\n", call.title))
        } else {
            (
                format!("{} — {}", call.title, when.to_lowercase()),
                String::new(),
            )
        };
        self.notify(Message {
            notice: Notice::Starting(call.id),
            title,
            body: format!("{about}{}", account.join(" · "))
                .trim_end()
                .to_owned(),
            yes: Some(self.tr("Войти и записать", "Join and record")),
            no: Some(self.tr("Без записи", "Just join")),
        });
    }

    fn call_is_over(&mut self) {
        if !self.recorder.is_active() {
            return;
        }
        let ms = self.recorder.elapsed().as_millis() as u64;
        let title = self.recorder.title.text.trim().to_owned();
        let length = format::duration(ms, self.settings.ui_language);
        self.notify(Message {
            notice: Notice::Recording,
            title: self
                .tr(
                    "Все вышли, собираю итоги",
                    "Everyone left, writing the summary",
                )
                .to_owned(),
            body: if title.is_empty() {
                length
            } else {
                format!("{title} · {length}")
            },
            yes: Some(self.tr("Продолжить запись", "Keep recording")),
            no: None,
        });
        self.stop_recording();
    }

    /// Says that a call in the background is ready, or that it did not work out.
    pub(super) fn announce(&mut self, id: String, status: &MeetingStatus) {
        if self.desk.in_front {
            return;
        }
        let failure = match status {
            MeetingStatus::Ready => None,
            MeetingStatus::Failed { .. } => Some(self.tr(
                "Не получилось обработать звонок",
                "Could not process the call",
            )),
            _ => return,
        };
        self.request(
            move |api| async move { api.backend.get_meeting(&id).await },
            move |s, detail, _| {
                let (title, body) = match failure {
                    Some(failure) => (failure, detail.meeting.title.clone()),
                    None => s.result(&detail),
                };
                s.notify(Message {
                    notice: Notice::Call(detail.meeting.id.to_string()),
                    title: title.to_owned(),
                    body,
                    yes: Some(s.tr("Открыть", "Open")),
                    no: Some(s.tr("Позже", "Later")),
                });
            },
        );
    }

    fn result(&self, detail: &MeetingDetail) -> (&'static str, String) {
        let title = detail.meeting.title.clone();
        let Some(summary) = &detail.summary else {
            return (
                self.tr("Расшифровка готова", "The transcript is ready"),
                title,
            );
        };
        let mine = summary
            .tasks
            .iter()
            .filter(|t| t.owner.as_deref() == Some(SPEAKER_ME))
            .count();
        let tasks = format::tasks(summary.tasks.len(), mine, self.settings.ui_language);
        let body = match tasks {
            Some(tasks) => format!("{title}\n{tasks}"),
            None => title,
        };
        (self.tr("Итоги готовы", "The summary is ready"), body)
    }

    pub fn on_notice(&mut self, notice: Notice, answer: Answer, tx: &mut Tx) {
        match (notice, answer) {
            (Notice::Call(id), Answer::Opened | Answer::Yes) => {
                self.open_meeting(&id, None);
                self.open_window();
            }
            (Notice::Starting(_), Answer::Opened) => self.open_calendar_from_panel(),
            (Notice::Starting(id), answer) => self.join_event(id, answer == Answer::Yes),
            (Notice::Detected(_), Answer::Opened) => {
                self.open_recording();
                self.open_window();
            }
            (Notice::Detected(id), answer) => self.answer_detected(id, answer == Answer::Yes),
            (Notice::Recording, Answer::Yes) => self.keep_recording(),
            (Notice::Account, Answer::Opened | Answer::Yes) => {
                self.open_settings(SettingsTab::Accounts);
                self.open_window();
            }
            (Notice::Recording, Answer::Opened) => self.open_window(),
            (_, Answer::No) => {}
        }
        tx.instant();
    }

    fn answer_detected(&mut self, id: String, record: bool) {
        self.request(
            move |api| async move { api.integrations.resolve_detected_call(&id, record).await },
            |s, outcome, tx| {
                if let Some(outcome) = outcome {
                    s.join_call(outcome, tx);
                }
            },
        );
    }

    /// The call went on after all: records the rest of it under the same name.
    fn keep_recording(&mut self) {
        let title = self.recorder.finished.as_ref().map(|f| f.name.clone());
        self.start_recording(RecorderStartOptions {
            title,
            mic_device: self.microphone(),
            ..Default::default()
        });
    }

    /// Tells about a failure where the user is: in the window, or in a notification.
    pub(super) fn warn(&mut self, error: &Error) {
        let words = friendly(error);
        if !self.desk.in_front {
            let title = match self.settings.ui_language {
                UiLanguage::Ru => "Не получилось",
                UiLanguage::En => "Something went wrong",
            };
            self.notify(Message {
                notice: Notice::Recording,
                title: title.to_owned(),
                body: words.to_owned(),
                yes: None,
                no: None,
            });
        }
        self.say(words);
    }
}
