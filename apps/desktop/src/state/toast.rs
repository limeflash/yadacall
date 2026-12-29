use std::time::Duration;

use rune::Tx;

use super::State;

const SHOWN: Duration = Duration::from_secs(5);

/// A short message at the bottom of the window.
pub struct Toast {
    pub text: String,
    pub action: Option<ToastAction>,
    id: u64,
}

type Run = Box<dyn FnOnce(&mut State, &mut Tx)>;

pub struct ToastAction {
    pub label: &'static str,
    run: Run,
}

impl State {
    pub fn say(&mut self, text: impl Into<String>) {
        self.show_toast(text.into(), None);
    }

    /// Says something and offers one thing to do about it.
    pub fn offer(
        &mut self,
        text: impl Into<String>,
        label: &'static str,
        run: impl FnOnce(&mut State, &mut Tx) + 'static,
    ) {
        let run = Box::new(run);
        self.show_toast(text.into(), Some(ToastAction { label, run }));
    }

    pub fn take_toast_action(&mut self, tx: &mut Tx) {
        if let Some(action) = self.toast.take().and_then(|toast| toast.action) {
            (action.run)(self, tx);
        }
    }

    fn show_toast(&mut self, text: String, action: Option<ToastAction>) {
        let id = self.toast.as_ref().map_or(0, |toast| toast.id) + 1;
        self.toast = Some(Toast { text, action, id });
        self.later(SHOWN, move |s, _| {
            let expired = s.toast.as_ref().is_some_and(|toast| toast.id == id);
            if expired {
                s.toast = None;
            }
            expired
        });
    }
}
