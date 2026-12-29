use yc_app::api::{Backend, MemoryView};

use super::State;

/// What the assistant remembers, as the settings show it.
#[derive(Default)]
pub struct Memory {
    pub view: Option<MemoryView>,
    pub confirm_clear: bool,
}

impl State {
    pub fn refresh_memory(&mut self) {
        self.page.memory.confirm_clear = false;
        self.request(
            |api| async move { api.backend.memory().await },
            |s, view, _| s.page.memory.view = Some(view),
        );
    }

    pub fn enable_memory(&mut self, on: bool) {
        self.change_memory(move |api| async move { api.enable_memory(on).await });
    }

    pub fn remove_note(&mut self, id: u64) {
        self.change_memory(move |api| async move { api.remove_note(id).await });
    }

    pub fn clear_memory(&mut self) {
        self.page.memory.confirm_clear = false;
        self.change_memory(|api| async move { api.clear_memory().await });
    }

    fn change_memory<F>(&mut self, work: impl FnOnce(std::sync::Arc<dyn Backend>) -> F)
    where
        F: Future<Output = yc_core::Result<()>> + Send + 'static,
    {
        self.request(
            move |api| {
                let work = work(api.backend.clone());
                async move {
                    let done = work.await;
                    Ok((api.backend.memory().await?, done.err()))
                }
            },
            |s, (view, error), _| {
                s.page.memory.view = Some(view);
                if let Some(error) = error {
                    s.fail(&error);
                }
            },
        );
    }

    /// Takes back what the last question changed in the memory.
    pub fn undo_remembered(&mut self) {
        let changes = std::mem::take(&mut self.ask.remembered);
        let numbers = changes.iter().map(|change| change.number).collect();
        self.request(
            move |api| async move { api.backend.undo_memory(numbers).await },
            |s, (), _| s.say(s.tr("Память как была", "The memory is as it was")),
        );
    }
}
