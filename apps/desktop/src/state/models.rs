use yc_app::api::{ModelDownload, ModelEntry, ModelKind, ModelsOverview, UiLanguage};
use yc_core::events::DownloadState;

use super::State;
use crate::format;

/// Speech models by TinyASR come as one built-in model and small ones for more languages.
const TINY: &str = "TinyASR";
const BUILT_IN: &str = "builtin";

#[derive(Default)]
pub struct Models {
    pub overview: Option<ModelsOverview>,
    pub more_languages: bool,
    pub more_speech: bool,
    pub more_calls: bool,
    /// The model whose removal waits for a yes.
    pub removing: Option<String>,
}

impl Models {
    pub fn all(&self) -> &[ModelEntry] {
        self.overview
            .as_ref()
            .map_or(&[], |overview| &overview.models)
    }

    pub fn get(&self, id: &str) -> Option<&ModelEntry> {
        self.all().iter().find(|model| model.id == id)
    }

    pub fn built_in(&self) -> Option<&ModelEntry> {
        self.all().iter().find(|model| is_built_in(model))
    }

    pub fn languages(&self) -> impl Iterator<Item = &ModelEntry> {
        self.all()
            .iter()
            .filter(|model| model.family == TINY && !is_built_in(model))
    }

    pub fn speech(&self) -> impl Iterator<Item = &ModelEntry> {
        self.all()
            .iter()
            .filter(|model| model.kind == ModelKind::Asr && model.family != TINY)
    }

    pub fn calls(&self) -> impl Iterator<Item = &ModelEntry> {
        self.all()
            .iter()
            .filter(|model| model.kind != ModelKind::Asr)
    }

    pub fn active(&self, kind: ModelKind) -> Option<&ModelEntry> {
        self.all()
            .iter()
            .find(|model| model.kind == kind && model.active)
    }

    /// The models dictation can use; a language pack works as a part of the built-in one.
    pub fn for_dictation(&self) -> impl Iterator<Item = &ModelEntry> {
        self.built_in()
            .into_iter()
            .chain(self.speech().filter(|model| model.installed))
    }

    /// The model that hears dictation: the chosen one, else the one for calls, else the built-in one.
    pub fn dictation(&self, chosen: Option<&str>) -> Option<&ModelEntry> {
        self.for_dictation()
            .find(|model| Some(model.id.as_str()) == chosen)
            .or_else(|| self.active(ModelKind::Asr))
            .or_else(|| self.built_in())
    }

    fn get_mut(&mut self, id: &str) -> Option<&mut ModelEntry> {
        self.overview
            .as_mut()?
            .models
            .iter_mut()
            .find(|model| model.id == id)
    }
}

/// Gives the words while they are being said; the other models give the text at the end.
pub fn hears_live(model: &ModelEntry) -> bool {
    model.family == TINY
}

pub fn is_built_in(model: &ModelEntry) -> bool {
    model.tags.iter().any(|tag| tag == BUILT_IN)
}

/// Language packs go by the languages they add.
fn shown_name(model: &ModelEntry, lang: UiLanguage) -> String {
    if model.family != TINY || is_built_in(model) {
        return model.name.clone();
    }
    let names: Vec<_> = model
        .languages
        .iter()
        .filter_map(|code| Some(format::language(code, lang)?.1))
        .collect();
    names.join(", ")
}

impl State {
    pub fn refresh_models(&mut self) {
        self.request(
            |api| async move { api.backend.models_overview().await },
            |s, overview, _| s.models.overview = Some(overview),
        );
    }

    /// Starts a download or goes on with an unfinished one.
    pub fn download_model(&mut self, id: &str) {
        if let Some(model) = self.models.get_mut(id) {
            let total_bytes = model.size_bytes;
            let download = model.download.get_or_insert(ModelDownload {
                state: DownloadState::Queued,
                done_bytes: 0,
                total_bytes,
                bytes_per_sec: 0,
                eta_secs: None,
            });
            download.state = DownloadState::Queued;
        }
        let id = id.to_owned();
        self.request(
            move |api| async move {
                let events = api.events.clone();
                api.backend.model_download(&id, events).await
            },
            |_, (), _| {},
        );
    }

    pub fn pause_model(&mut self, id: &str) {
        let id = id.to_owned();
        self.request(
            move |api| async move { api.backend.model_pause(&id).await },
            |_, (), _| {},
        );
    }

    pub fn cancel_model(&mut self, id: &str) {
        let id = id.to_owned();
        self.request(
            move |api| async move { api.backend.model_cancel(&id).await },
            |s, (), _| s.refresh_models(),
        );
    }

    pub fn remove_model(&mut self) {
        let Some(id) = self.models.removing.take() else {
            return;
        };
        self.request(
            move |api| async move { api.backend.model_remove(&id).await },
            |s, (), _| {
                s.refresh_models();
                s.dictation.reload_speech();
            },
        );
    }

    pub fn use_model(&mut self, id: &str) {
        let id = id.to_owned();
        self.request(
            move |api| async move { api.backend.model_set_active(&id).await },
            |s, (), _| {
                s.refresh_models();
                s.dictation.reload_speech();
            },
        );
    }

    pub fn on_download(&mut self, id: String, download: ModelDownload) -> bool {
        let done = download.state == DownloadState::Done;
        let lang = self.settings.ui_language;
        let shown = self.models.get_mut(&id).map(|model| {
            model.installed |= done;
            model.download = (!done).then_some(download);
            let speech = model.kind == ModelKind::Asr;
            let pack = model.family == TINY;
            (
                shown_name(model, lang),
                speech && pack,
                speech && !pack && !model.active,
            )
        });
        if !done {
            return shown.is_some();
        }
        self.refresh_models();
        let Some((name, is_pack, can_be_main)) = shown else {
            return false;
        };
        if is_pack {
            self.dictation.reload_speech();
        }
        let text = format!(
            "{name} {}",
            self.tr("— скачано и проверено", "— downloaded and checked")
        );
        if can_be_main {
            let label = self.tr("Сделать основной", "Make it the main one");
            self.offer(text, label, move |s, _| s.use_model(&id));
        } else {
            self.say(text);
        }
        true
    }
}
