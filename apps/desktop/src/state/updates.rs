use rune::Tx;
use rune_update::machine::View;
use rune_update::service::UpdaterService;
use yc_app::api::UiLanguage;

use super::State;
use crate::platform::updates;

/// What is known about a newer version of the app.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Update {
    /// This build does not update itself.
    #[default]
    Off,
    Unknown,
    Checking,
    Latest,
    Downloading {
        version: String,
        percent: Option<u8>,
    },
    /// Downloaded and checked, takes a restart.
    Ready(String),
    /// Has to be downloaded by hand.
    Manual(String),
    Installing,
    Failed,
}

#[derive(Default)]
pub struct Updates {
    pub now: Update,
    service: Option<UpdaterService>,
    offered: Option<String>,
}

impl Updates {
    pub fn is_ready(&self) -> bool {
        matches!(self.now, Update::Ready(_))
    }

    /// A downloaded version replaces this one while the app closes.
    pub fn quitting(&mut self) {
        if let Some(mut service) = self.service.take() {
            service.quitting();
            service.finish_quit();
        }
    }

    fn look(&self) -> Update {
        let Some(service) = &self.service else {
            return Update::Off;
        };
        let snapshot = service.snapshot();
        match &snapshot.state {
            View::Starting | View::Idle | View::Installed(_) => Update::Unknown,
            View::Disabled => Update::Off,
            View::Checking => Update::Checking,
            View::UpToDate => Update::Latest,
            View::Downloading(version) => {
                let part = snapshot.progress.and_then(|progress| progress.fraction());
                Update::Downloading {
                    version: version.clone(),
                    percent: part.map(|part| (part * 100.0) as u8),
                }
            }
            View::Ready(version) => Update::Ready(version.clone()),
            View::DownloadRequired(version) => Update::Manual(version.clone()),
            View::Installing(_) => Update::Installing,
            View::Error(error) => {
                if self.now != Update::Failed {
                    tracing::warn!(error, "could not update the app");
                }
                Update::Failed
            }
        }
    }
}

impl State {
    pub(super) fn start_updates(&mut self) {
        self.updates.service = updates::start(&self.handle);
        self.updates.now = self.updates.look();
    }

    pub fn check_for_updates(&mut self) {
        if let Some(service) = &mut self.updates.service {
            service.check();
        }
        self.updates.now = self.updates.look();
    }

    /// Restarts into the downloaded version, or opens the page with it.
    pub fn install_update(&mut self) {
        if self.recorder.is_busy() {
            self.say(self.tr("Сначала закончи запись", "Finish the recording first"));
            return;
        }
        if let Some(service) = &mut self.updates.service {
            service.install();
        }
        self.updates.now = self.updates.look();
    }

    /// Returns whether anything on screen changed.
    pub fn follow_updates(&mut self, tx: &mut Tx) -> bool {
        let Some(service) = &mut self.updates.service else {
            return false;
        };
        service.poll();
        if service.take_handoff_quit() {
            tx.quit();
            return false;
        }
        let now = self.updates.look();
        if self.updates.now == now {
            return false;
        }
        self.updates.now = now;
        if let Update::Ready(version) = &self.updates.now
            && self.updates.offered.as_ref() != Some(version)
        {
            let version = version.clone();
            let words = match self.settings.ui_language {
                UiLanguage::Ru => format!("Готова новая версия, {version}"),
                UiLanguage::En => format!("Version {version} is ready"),
            };
            self.updates.offered = Some(version);
            self.offer(
                words,
                self.tr("Перезапустить", "Restart"),
                |s, _| s.install_update(),
            );
            self.follow_desk();
        }
        true
    }
}
