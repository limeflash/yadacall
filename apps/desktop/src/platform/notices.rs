use rune::AppHandle;
use rune_notify::{Click, Identity, Notification};

use crate::state::State;

const KIND: &str = "kind";
const ABOUT: &str = "about";

/// What a click on a notification is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// A saved call: its transcript or summary.
    Call(String),
    /// A call from the calendar that starts soon.
    Starting(String),
    /// A call the user is in that no calendar knows.
    Detected(String),
    /// The recording that runs or has just ended.
    Recording,
    /// An account needs signing in again.
    Account,
}

/// A notification with up to two buttons.
pub struct Message {
    pub notice: Notice,
    pub title: String,
    pub body: String,
    pub yes: Option<&'static str>,
    pub no: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The notification itself was pressed.
    Opened,
    Yes,
    No,
}

/// Has to run on the main thread before the app does, or the click that opened it is lost.
pub fn listen(app: &AppHandle<State>, app_id: &str) {
    if let Err(error) = rune_notify::register(&Identity::new(app_id, "YadaCall")) {
        tracing::warn!(error, "notifications are off");
    }
    let app = app.clone();
    rune_notify::on_click(move |click| {
        if let Some((notice, answer)) = read(&click) {
            app.update(move |s, tx| s.on_notice(notice, answer, tx));
        }
    });
}

pub fn post(message: Message) {
    let (kind, about) = match message.notice {
        Notice::Call(id) => ("call", id),
        Notice::Starting(id) => ("starting", id),
        Notice::Detected(id) => ("detected", id),
        Notice::Recording => ("recording", String::new()),
        Notice::Account => ("account", String::new()),
    };
    let mut notification = Notification::new(format!("{kind}-{about}"), message.title)
        .body(message.body)
        .info(KIND, kind)
        .info(ABOUT, about);
    for (id, label) in [("yes", message.yes), ("no", message.no)] {
        if let Some(label) = label {
            notification = notification.action(id, label);
        }
    }
    if !rune_notify::post(&notification) {
        tracing::debug!(kind, "the system did not take a notification");
    }
}

fn read(click: &Click) -> Option<(Notice, Answer)> {
    let about = click.get(ABOUT).unwrap_or_default().to_owned();
    let notice = match click.get(KIND)? {
        "call" => Notice::Call(about),
        "starting" => Notice::Starting(about),
        "detected" => Notice::Detected(about),
        "recording" => Notice::Recording,
        "account" => Notice::Account,
        _ => return None,
    };
    let answer = match click.action() {
        None => Answer::Opened,
        Some("yes") => Answer::Yes,
        Some(_) => Answer::No,
    };
    Some((notice, answer))
}
