use rune::TextEdit;
use yc_app::api::{
    ApiProvider, KeyAccount, KeyPatch, OllamaBase, OllamaStatus, ProviderTest, SettingsPatch,
    SummaryMode, SummaryPatch,
};

use super::State;

pub const CLAUDE_MODELS: [(&str, &str); 3] = [
    ("claude-sonnet-5-6", "Claude Sonnet 5.6"),
    ("claude-haiku-5-5", "Claude Haiku 5.5"),
    ("claude-opus-5-6", "Claude Opus 5.6"),
];

/// Who writes the summaries, as one list.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Writer {
    Computer,
    Ollama,
    OllamaCloud,
    Claude,
    OpenRouter,
    OpenAi,
    LmStudio,
    Nobody,
}

impl Writer {
    pub const ALL: [Writer; 8] = [
        Writer::Computer,
        Writer::Ollama,
        Writer::OllamaCloud,
        Writer::Claude,
        Writer::OpenRouter,
        Writer::OpenAi,
        Writer::LmStudio,
        Writer::Nobody,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Writer::Computer => "computer",
            Writer::Ollama => "ollama",
            Writer::OllamaCloud => "ollama-cloud",
            Writer::Claude => "claude",
            Writer::OpenRouter => "openrouter",
            Writer::OpenAi => "openai",
            Writer::LmStudio => "lm-studio",
            Writer::Nobody => "nobody",
        }
    }

    pub fn of(mode: &SummaryMode) -> Self {
        match mode {
            SummaryMode::Off => Writer::Nobody,
            SummaryMode::Local { .. } => Writer::Computer,
            SummaryMode::Ollama {
                base: OllamaBase::Local,
                ..
            } => Writer::Ollama,
            SummaryMode::Ollama {
                base: OllamaBase::Cloud,
                ..
            } => Writer::OllamaCloud,
            SummaryMode::Api { provider, .. } => match provider {
                ApiProvider::Anthropic => Writer::Claude,
                ApiProvider::OpenRouter => Writer::OpenRouter,
                ApiProvider::OpenAiCompatible => Writer::OpenAi,
                ApiProvider::LmStudio => Writer::LmStudio,
            },
        }
    }

    fn mode(self) -> SummaryMode {
        let api = |provider, model: &str, url: Option<&str>| SummaryMode::Api {
            provider,
            model: model.to_owned(),
            base_url: url.map(str::to_owned),
        };
        let ollama = |base| SummaryMode::Ollama {
            base,
            model: String::new(),
        };
        match self {
            Writer::Computer => SummaryMode::default(),
            Writer::Ollama => ollama(OllamaBase::Local),
            Writer::OllamaCloud => ollama(OllamaBase::Cloud),
            Writer::Claude => api(ApiProvider::Anthropic, CLAUDE_MODELS[0].0, None),
            Writer::OpenRouter => api(ApiProvider::OpenRouter, "", None),
            Writer::OpenAi => api(
                ApiProvider::OpenAiCompatible,
                "",
                Some("https://api.openai.com/v1"),
            ),
            Writer::LmStudio => api(ApiProvider::LmStudio, "", Some("http://127.0.0.1:1234/v1")),
            Writer::Nobody => SummaryMode::Off,
        }
    }

    /// Where the key of this service is kept.
    pub fn key(self) -> Option<KeyAccount> {
        match self {
            Writer::Claude => Some(KeyAccount::Anthropic),
            Writer::OpenRouter => Some(KeyAccount::OpenRouter),
            Writer::OpenAi => Some(KeyAccount::OpenAi),
            Writer::OllamaCloud => Some(KeyAccount::OllamaCloud),
            _ => None,
        }
    }

    pub fn ollama(self) -> Option<OllamaBase> {
        match self {
            Writer::Ollama => Some(OllamaBase::Local),
            Writer::OllamaCloud => Some(OllamaBase::Cloud),
            _ => None,
        }
    }
}

#[derive(Default)]
pub enum Trial {
    #[default]
    Idle,
    Running,
    Done(ProviderTest),
}

#[derive(Default)]
pub struct Summaries {
    pub ollama: Option<OllamaStatus>,
    pub trial: Trial,
    pub key: TextEdit,
    pub model: TextEdit,
    pub address: TextEdit,
    turn: u64,
}

impl State {
    pub fn writer(&self) -> Writer {
        Writer::of(&self.settings.summaries.mode)
    }

    pub fn has_key(&self, account: KeyAccount) -> bool {
        let keys = self.settings.summaries.keys_set;
        match account {
            KeyAccount::Anthropic => keys.anthropic,
            KeyAccount::OpenAi => keys.open_ai,
            KeyAccount::OpenRouter => keys.open_router,
            KeyAccount::OllamaCloud => keys.ollama_cloud,
        }
    }

    /// Fills the fields of the chosen service.
    pub fn open_summaries(&mut self) {
        let (model, address) = match &self.settings.summaries.mode {
            SummaryMode::Api {
                model, base_url, ..
            } => (model.clone(), base_url.clone().unwrap_or_default()),
            _ => Default::default(),
        };
        let turn = self.page.summaries.turn + 1;
        self.page.summaries = Summaries {
            model: TextEdit::new(model),
            address: TextEdit::new(address),
            turn,
            ..Summaries::default()
        };
        self.find_ollama();
    }

    pub fn choose_writer(&mut self, id: &str) {
        let Some(writer) = Writer::ALL.into_iter().find(|w| w.id() == id) else {
            return;
        };
        if writer != self.writer() {
            self.set_summary_mode(writer.mode());
            self.open_summaries();
        }
    }

    fn set_summary_mode(&mut self, mode: SummaryMode) {
        self.page.summaries.trial = Trial::Idle;
        let summaries = Some(SummaryPatch {
            mode: Some(mode),
            key: None,
        });
        self.change(SettingsPatch {
            summaries,
            ..Default::default()
        });
    }

    pub fn choose_summary_model(&mut self, name: &str) {
        let mut mode = self.settings.summaries.mode.clone();
        match &mut mode {
            SummaryMode::Ollama { model, .. } | SummaryMode::Api { model, .. } => {
                name.clone_into(model);
            }
            _ => return,
        }
        self.set_summary_mode(mode);
    }

    /// Saves the typed model name and address when they differ from the saved ones.
    pub fn save_service(&mut self) {
        let mut mode = self.settings.summaries.mode.clone();
        let SummaryMode::Api {
            model, base_url, ..
        } = &mut mode
        else {
            return;
        };
        let fields = &self.page.summaries;
        fields.model.text.trim().clone_into(model);
        if base_url.is_some() || !fields.address.text.trim().is_empty() {
            *base_url = Some(fields.address.text.trim().to_owned());
        }
        if mode != self.settings.summaries.mode {
            self.set_summary_mode(mode);
        }
    }

    pub fn save_key(&mut self, account: KeyAccount) {
        let value = std::mem::take(&mut self.page.summaries.key)
            .text
            .trim()
            .to_owned();
        if !value.is_empty() {
            self.write_key(account, value);
        }
    }

    pub fn remove_key(&mut self, account: KeyAccount) {
        self.write_key(account, String::new());
    }

    fn write_key(&mut self, account: KeyAccount, value: String) {
        self.page.summaries.trial = Trial::Idle;
        let key = Some(KeyPatch { account, value });
        let summaries = Some(SummaryPatch { mode: None, key });
        self.change(SettingsPatch {
            summaries,
            ..Default::default()
        });
        self.find_ollama();
    }

    /// Asks Ollama for its models; the first usable one is taken when none was chosen.
    pub fn find_ollama(&mut self) {
        let Some(base) = self.writer().ollama() else {
            return;
        };
        self.page.summaries.turn += 1;
        let turn = self.page.summaries.turn;
        self.request(
            move |api| async move { api.backend.ollama_status(base).await },
            move |s, status, _| {
                if s.page.summaries.turn != turn {
                    return;
                }
                let unset = matches!(
                    &s.settings.summaries.mode,
                    SummaryMode::Ollama { model, .. } if model.is_empty()
                );
                let usable = || status.models.iter().filter(|m| !m.name.contains("embed"));
                let first = usable().find(|m| m.cloud).or_else(|| usable().next());
                let first = first.map(|m| m.name.clone()).filter(|_| unset);
                s.page.summaries.ollama = Some(status);
                if let Some(name) = first {
                    s.choose_summary_model(&name);
                }
            },
        );
    }

    /// Sends one short request to the chosen service.
    pub fn try_writer(&mut self) {
        self.save_service();
        self.page.summaries.trial = Trial::Running;
        let turn = self.page.summaries.turn;
        let mode = self.settings.summaries.mode.clone();
        self.request(
            move |api| async move {
                Ok(api
                    .backend
                    .test_summary_provider(Some(mode))
                    .await
                    .unwrap_or_else(|error| ProviderTest {
                        ok: false,
                        latency_ms: 0,
                        reply: None,
                        error: Some(yc_app::messages::friendly(&error).to_owned()),
                    }))
            },
            move |s, result, _| {
                if s.page.summaries.turn == turn {
                    s.page.summaries.trial = Trial::Done(result);
                }
            },
        );
    }
}
