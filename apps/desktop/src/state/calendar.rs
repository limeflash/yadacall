use chrono::{DateTime, Duration, Local, NaiveDate, Utc};
use yc_app::integrations::{AgendaEvent, CalendarAccount, TimeRange};

use super::State;
use crate::format;
use crate::screens::Route;

/// Closer than this a countdown shows seconds.
pub const CLOSE: Duration = Duration::minutes(10);

/// Calls from the connected calendars, today's and tomorrow's.
#[derive(Default)]
pub struct Calendar {
    pub accounts: Vec<CalendarAccount>,
    pub events: Vec<AgendaEvent>,
    /// The only account on show; all of them when empty.
    pub only: Option<String>,
    pub past_open: bool,
    day: Option<NaiveDate>,
}

impl Calendar {
    pub fn account(&self, id: &str) -> Option<&CalendarAccount> {
        self.accounts.iter().find(|account| account.id == id)
    }

    /// The call to get ready for: the first one neither over nor recorded.
    pub fn next(&self, now: DateTime<Utc>) -> Option<&AgendaEvent> {
        self.events
            .iter()
            .find(|e| e.end > now && e.meeting_id.is_none())
    }

    /// The next call when it is close, or already on.
    pub fn soon(&self, now: DateTime<Utc>) -> Option<&AgendaEvent> {
        self.next(now).filter(|event| event.start - now < CLOSE)
    }

    pub fn shown(&self) -> impl Iterator<Item = &AgendaEvent> {
        let only = self.only.as_deref();
        self.events
            .iter()
            .filter(move |e| only.is_none_or(|id| e.account_id == id))
    }

    fn needs_seconds(&self, now: DateTime<Utc>) -> bool {
        self.shown()
            .find(|e| e.end > now)
            .is_some_and(|e| e.start - now < CLOSE)
    }
}

impl State {
    /// Moves the clock the screens count from, now and as often as the open one needs.
    pub fn keep_time(&mut self) {
        self.now = Utc::now();
        self.clock_turn += 1;
        if self
            .calendar
            .day
            .is_some_and(|day| day != format::day_of(self.now))
        {
            self.refresh_agenda();
        }
        let turn = self.clock_turn;
        let to_second = 1000 - u64::from(self.now.timestamp_subsec_millis()).min(999);
        let to_minute = to_second + (59 - self.now.timestamp().rem_euclid(60) as u64) * 1000;
        self.follow_desk();
        let on_screen = self.desk.panel_open || self.route == Route::Calendar;
        let by_seconds = (on_screen && self.calendar.needs_seconds(self.now))
            || (self.settings.calls && self.calendar.soon(self.now).is_some());
        let wait = if by_seconds { to_second } else { to_minute };
        self.later(std::time::Duration::from_millis(wait), move |s, _| {
            if s.clock_turn != turn {
                return false;
            }
            s.keep_time();
            s.desk.panel_open || matches!(s.route, Route::Calls | Route::Calendar)
        });
    }

    pub fn refresh_agenda(&mut self) {
        let today = Local::now().date_naive();
        self.calendar.day = Some(today);
        let midnight = today
            .and_time(chrono::NaiveTime::MIN)
            .and_local_timezone(Local)
            .earliest();
        let from = midnight.map_or_else(Utc::now, |start| start.with_timezone(&Utc));
        let range = TimeRange {
            from,
            to: from + Duration::days(2),
        };
        self.request(
            |api| async move {
                let accounts = api.integrations.accounts().await?;
                Ok((accounts, api.integrations.agenda(range).await?))
            },
            |s, (accounts, events), _| {
                let calendar = &mut s.calendar;
                calendar.accounts = accounts;
                calendar.events = events;
                if calendar
                    .only
                    .as_ref()
                    .is_some_and(|id| calendar.account(id).is_none())
                {
                    calendar.only = None;
                }
                s.keep_time();
            },
        );
    }

    pub fn set_event_recording(&mut self, id: &str, record: bool) {
        if let Some(event) = self.calendar.events.iter_mut().find(|e| e.id == id) {
            event.will_record = record;
        }
        let id = id.to_owned();
        self.request(
            move |api| async move { api.integrations.set_event_recording(&id, record).await },
            |_, (), _| {},
        );
    }

    /// Opens a scheduled call in the browser, recording it or not.
    pub fn join_event(&mut self, id: String, record: bool) {
        self.request(
            move |api| async move {
                if record {
                    api.integrations.join_and_record(&id).await
                } else {
                    api.integrations.join_without_recording(&id).await
                }
            },
            move |s, outcome, tx| {
                if !record && !outcome.account_email.is_empty() {
                    let (opened, aside) = (
                        s.tr("Открыл в", "Opened in"),
                        s.tr("без записи", "not recording"),
                    );
                    s.say(format!("{opened} {} — {aside}", outcome.account_email));
                }
                s.join_call(outcome, tx);
            },
        );
    }
}
