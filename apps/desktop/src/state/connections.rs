use rune::TextEdit;
use yc_app::integrations::{CalendarAccount, Connection, RecordPolicy, ReminderSettings};

use super::State;

/// Services, calendar accounts and what happens before a call.
#[derive(Default)]
pub struct Connections {
    pub services: Vec<Connection>,
    pub reminders: ReminderSettings,
    /// Step 1..=3 of signing in to a new Google account.
    pub signing_in: Option<u8>,
    /// The account whose removal waits for a yes.
    pub removing: Option<String>,
    /// The address of an ICS calendar being pasted.
    pub link: Option<TextEdit>,
    pub link_busy: bool,
}

impl Connections {
    pub fn sign_in_step(&mut self, step: u8) {
        if let Some(current) = &mut self.signing_in {
            *current = step;
        }
    }
}

impl State {
    pub fn refresh_connections(&mut self) {
        self.request(
            |api| async move { api.integrations.connections().await },
            |s, services, _| s.connections.services = services,
        );
        self.refresh_reminders();
        self.refresh_agenda();
    }

    pub fn refresh_reminders(&mut self) {
        self.request(
            |api| async move { api.integrations.reminder_settings().await },
            |s, reminders, _| s.connections.reminders = reminders,
        );
    }

    pub fn change_reminders(&mut self, edit: impl FnOnce(&mut ReminderSettings)) {
        edit(&mut self.connections.reminders);
        let reminders = self.connections.reminders.clone();
        self.request(
            move |api| async move { api.integrations.set_reminder_settings(reminders).await },
            |s, saved, _| s.connections.reminders = saved,
        );
    }

    pub fn toggle_want(&mut self, id: &str) {
        if let Some(service) = self.connections.services.iter_mut().find(|c| c.id == id) {
            service.want = !service.want;
        }
        let id = id.to_owned();
        self.request(
            move |api| async move { api.integrations.toggle_want(&id).await },
            |_, _, _| {},
        );
    }

    /// Opens the browser to sign in; the window waits for the answer.
    pub fn add_google_account(&mut self) {
        if self.connections.signing_in.is_some() {
            return;
        }
        self.connections.signing_in = Some(1);
        self.request(
            |api| async move { Ok(api.integrations.add_google_account().await) },
            |s, added, _| {
                s.connections.signing_in = None;
                match added {
                    Ok(account) => s.account_added(&account),
                    Err(yc_core::Error::Cancelled) => {}
                    Err(error) => s.fail(&error),
                }
            },
        );
    }

    pub fn cancel_sign_in(&mut self) {
        self.connections.signing_in = None;
        self.request(
            |api| async move { api.integrations.cancel_add_account().await },
            |_, (), _| {},
        );
    }

    pub fn sign_in_again(&mut self, id: &str) {
        self.edit_account(id, |account| {
            account.status = yc_app::integrations::AccountStatus::Connecting;
        });
        let id = id.to_owned();
        self.request(
            move |api| async move { Ok(api.integrations.reauth_account(&id).await) },
            |s, result, _| {
                match result {
                    Ok(_) | Err(yc_core::Error::Cancelled) => {}
                    Err(error) => s.fail(&error),
                }
                s.refresh_agenda();
            },
        );
    }

    pub fn set_policy(&mut self, id: &str, policy: RecordPolicy) {
        self.edit_account(id, |account| account.record_policy = policy);
        let id = id.to_owned();
        self.request(
            move |api| async move { api.integrations.set_account_policy(&id, policy).await },
            |s, (), _| s.refresh_agenda(),
        );
    }

    pub fn show_account(&mut self, id: &str, visible: bool) {
        self.edit_account(id, |account| account.visible = visible);
        let id = id.to_owned();
        self.request(
            move |api| async move { api.integrations.set_account_visible(&id, visible).await },
            |s, (), _| s.refresh_agenda(),
        );
    }

    pub fn remove_account(&mut self) {
        let Some(id) = self.connections.removing.take() else {
            return;
        };
        self.request(
            move |api| async move { api.integrations.remove_account(&id).await },
            |s, (), _| s.refresh_agenda(),
        );
    }

    pub fn add_calendar_link(&mut self) {
        let Some(link) = &self.connections.link else {
            return;
        };
        let url = link.text.trim().to_owned();
        if url.is_empty() || std::mem::replace(&mut self.connections.link_busy, true) {
            return;
        }
        self.request(
            move |api| async move { Ok(api.integrations.add_calendar_link(&url).await) },
            |s, added, _| {
                s.connections.link_busy = false;
                match added {
                    Ok(account) => {
                        s.connections.link = None;
                        s.account_added(&account);
                    }
                    Err(error) => s.fail(&error),
                }
            },
        );
    }

    fn account_added(&mut self, account: &CalendarAccount) {
        let name = if account.email.is_empty() {
            &account.label
        } else {
            &account.email
        };
        self.say(format!("{name} {}", self.tr("подключён", "is connected")));
        self.refresh_connections();
    }

    fn edit_account(&mut self, id: &str, edit: impl FnOnce(&mut CalendarAccount)) {
        if let Some(account) = self.calendar.accounts.iter_mut().find(|a| a.id == id) {
            edit(account);
        }
    }
}
