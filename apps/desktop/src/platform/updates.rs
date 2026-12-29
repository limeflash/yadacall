//! New versions from the GitHub releases, signed with the key below.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rune::{AppHandle, QuitReason};
use rune_update::apply::{ApplyHostConfig, run_if_asked_with};
use rune_update::config::UpdaterConfig;
use rune_update::feed::{Feed, GitHubReleasesFeed, StaticJsonFeed};
use rune_update::model::BuildChannel;
use rune_update::platform::PlatformBuilder;
use rune_update::service::{QuitDecision, QuitRequester, UpdaterService};
use rune_update::trust::{SignatureMode, TrustPolicy};

use crate::app::APP_ID;
use crate::state::State;

const OWNER: &str = "limeflash";
const REPO: &str = "yadacall";
/// Not `latest.json`: versions before 0.2 look for that one and expect another format.
const MANIFEST: &str = "update.json";
const PUBLIC_KEY: [u8; 32] = *include_bytes!("../../assets/update.pub");
/// Takes updates from this address instead, to try them out.
const FEED_ENV: &str = "YADACALL_UPDATE_FEED";

const FIRST_CHECK: Duration = Duration::from_secs(30);
const CHECK_EVERY: Duration = Duration::from_secs(6 * 3600);

/// Runs what the updater and the Windows installer start the app for; must come first in `main`.
pub fn run_if_asked() {
    let host = ApplyHostConfig::new(|| Some(crate::services::data_dir()));
    #[cfg(windows)]
    let host = host.with_windows(|| rune_update::windows::supervisor::SupervisorConfig {
        product: Some(product()),
        ..Default::default()
    });
    run_if_asked_with(host);
}

#[cfg(windows)]
fn product() -> rune_update::win_install::ProductSpec {
    rune_update::win_install::ProductSpec::new(
        "YadaCall",
        APP_ID,
        "yadacall-desktop.exe",
        env!("CARGO_PKG_VERSION"),
    )
    .with_app_artifact(REPO, "desktop")
    .with_homepage("https://github.com/limeflash/yadacall")
    .with_protected_data_dirs(vec![crate::services::data_dir()])
}

fn test_feed() -> Option<String> {
    std::env::var(FEED_ENV).ok().filter(|url| !url.is_empty())
}

/// `None` for a build that is not to be replaced: a debug one or one with its own data folder.
pub fn start(handle: &AppHandle<State>) -> Option<UpdaterService> {
    let test_feed = test_feed();
    let is_own = cfg!(debug_assertions) || crate::services::is_set_apart();
    if rune::is_headless() || (is_own && test_feed.is_none()) {
        return None;
    }
    let mut config = UpdaterConfig::new("YadaCall", env!("CARGO_PKG_VERSION"))
        .with_channels(BuildChannel::Stable, "stable")
        .with_user_agent("YadaCall")
        .with_trust(TrustPolicy {
            ed25519_public_keys: vec![PUBLIC_KEY],
            signature_mode: SignatureMode::Required,
            enforce_monotonic_sequence: true,
            ..Default::default()
        });
    config.bundle_id = APP_ID.to_owned();
    config.updates_dir = Some(crate::services::data_dir().join("updates"));
    config.initial_delay = FIRST_CHECK;
    config.check_interval = CHECK_EVERY;
    config.install_on_quit = true;
    let feed: Arc<dyn Feed> = match test_feed {
        Some(url) => Arc::new(StaticJsonFeed::new(url)),
        None => {
            Arc::new(GitHubReleasesFeed::latest_download(OWNER, REPO).with_asset_name(MANIFEST))
        }
    };
    let executable: PathBuf = std::env::current_exe().ok()?;
    let platform_config = config.clone();
    let waker = handle.clone();
    Some(UpdaterService::start(
        &config,
        Box::new(move || {
            PlatformBuilder::new(executable, platform_config)
                .feed(feed)
                .build()
        }),
        None,
        None,
        Some(ask_to_quit(handle.clone())),
        Some(Arc::new(move || waker.update_if(State::follow_updates))),
    ))
}

fn ask_to_quit(handle: AppHandle<State>) -> QuitRequester {
    Arc::new(move |_, reply| {
        let reply = Mutex::new(Some(reply));
        let after = handle.clone();
        handle.request_quit_then(QuitReason::Update, move |agreed| {
            let decision = if agreed {
                QuitDecision::Approved
            } else {
                QuitDecision::Cancelled
            };
            if let Some(reply) = reply.lock().ok().and_then(|mut reply| reply.take()) {
                reply(decision);
            }
            after.update_if(State::follow_updates);
        });
    })
}
