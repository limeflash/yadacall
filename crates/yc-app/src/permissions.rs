//! OS permissions the recorder needs.
//!
//! * macOS microphone: `AVCaptureDevice` authorization status / request (Objective-C through `objc2`).
//! * macOS system audio: there is no public query, [`system_audio_state`] asks the private one.
//!   [`probe_system_audio`] runs a short real capture (with a system sound playing) and reports
//!   whether non-zero audio arrived; macOS shows its prompt the first time.
//! * Other platforms need no permission for either.
//!
//! [`open_system_settings`] opens the matching privacy pane.

#[cfg(target_os = "macos")]
use std::time::{Duration, Instant};

use yc_core::Result;
use yc_core::error::PermissionKind;
#[cfg(target_os = "macos")]
use yc_core::meeting::TrackKind;

use crate::api::PermissionState;

/// Current microphone permission.
pub fn microphone_state() -> PermissionState {
    #[cfg(target_os = "macos")]
    {
        mac::microphone_state()
    }
    #[cfg(not(target_os = "macos"))]
    {
        PermissionState::Granted
    }
}

/// Current macOS Screen Recording permission used by bookmark screenshots.
pub fn screen_recording_state() -> PermissionState {
    #[cfg(target_os = "macos")]
    {
        if mac::screen_recording_granted() {
            PermissionState::Granted
        } else {
            PermissionState::Denied
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        PermissionState::Granted
    }
}

/// Requests or opens the Screen Recording privacy pane. macOS requires the user to enable access there.
pub fn request_screen_recording() -> PermissionState {
    #[cfg(target_os = "macos")]
    {
        if mac::request_screen_recording() {
            PermissionState::Granted
        } else {
            open_system_settings(PermissionKind::ScreenRecording);
            PermissionState::Denied
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        PermissionState::Granted
    }
}

/// Asks for the microphone permission (macOS shows its prompt once) and returns the outcome.
pub async fn request_microphone() -> PermissionState {
    #[cfg(target_os = "macos")]
    {
        match microphone_state() {
            PermissionState::NotDetermined => {
                let granted = mac::request_microphone().await;
                if granted {
                    PermissionState::Granted
                } else {
                    PermissionState::Denied
                }
            }
            other => other,
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        PermissionState::Granted
    }
}

/// What macOS itself says about the system-audio permission, or `None` if it cannot be asked.
pub fn system_audio_state() -> Option<PermissionState> {
    #[cfg(target_os = "macos")]
    {
        tcc::system_audio_state()
    }
    #[cfg(not(target_os = "macos"))]
    {
        Some(PermissionState::Granted)
    }
}

/// Shows the macOS prompt for system audio, if the user has not answered it yet.
pub fn request_system_audio() {
    #[cfg(target_os = "macos")]
    tcc::request_system_audio();
}

/// Result of [`probe_system_audio`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemAudioProbe {
    /// Non-zero system audio arrived: the permission is granted.
    Heard,
    /// The capture ran but only digital silence arrived: macOS withheld the audio.
    Denied,
    /// The capture ran but the test sound could not be played, so silence proves nothing.
    Inconclusive,
}

/// Runs a 1-2 s system-audio capture to trigger the macOS permission prompt and checks that audio
/// arrives. Blocking: call from a blocking thread. Errors with `Error::Permission` when the capture
/// is refused outright.
pub fn probe_system_audio() -> Result<SystemAudioProbe> {
    #[cfg(not(target_os = "macos"))]
    {
        Ok(SystemAudioProbe::Heard)
    }
    #[cfg(target_os = "macos")]
    {
        let dir = std::env::temp_dir().join(format!("yadacall-audio-probe-{}", std::process::id()));
        let mut cfg = yc_audio::RecorderConfig::new(&dir);
        cfg.mic = None;
        cfg.system = true;
        cfg.prevent_sleep = false;
        cfg.skip_disk_check = true;
        let outcome = (|| {
            let handle = yc_audio::Recorder::start(cfg)?;
            let sound = std::process::Command::new("afplay")
                .args(["-v", "0.4", "/System/Library/Sounds/Tink.aiff"])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .ok();
            let played = sound.is_some();
            let started = Instant::now();
            let mut heard = false;
            while started.elapsed() < Duration::from_millis(1800) && !heard {
                std::thread::sleep(Duration::from_millis(100));
                heard = handle
                    .levels()
                    .get(TrackKind::System)
                    .is_some_and(|l| l.peak > 0.0);
            }
            if let Some(mut child) = sound {
                let _ = child.kill();
                let _ = child.wait();
            }
            let _ = handle.stop();
            Ok(if heard {
                SystemAudioProbe::Heard
            } else if played {
                SystemAudioProbe::Denied
            } else {
                SystemAudioProbe::Inconclusive
            })
        })();
        let _ = std::fs::remove_dir_all(&dir);
        outcome
    }
}

/// Opens the pane where macOS keeps who may put text into other apps.
pub fn open_accessibility_settings() {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .spawn();
}

/// Opens the OS privacy pane of a permission.
pub fn open_system_settings(kind: PermissionKind) {
    #[cfg(target_os = "macos")]
    {
        let pane = match kind {
            PermissionKind::Microphone => "Privacy_Microphone",
            PermissionKind::SystemAudio => "Privacy_AudioCapture",
            PermissionKind::ScreenRecording => "Privacy_ScreenCapture",
        };
        let _ = std::process::Command::new("open")
            .arg(format!(
                "x-apple.systempreferences:com.apple.preference.security?{pane}"
            ))
            .spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let page = match kind {
            PermissionKind::Microphone => "ms-settings:privacy-microphone",
            PermissionKind::SystemAudio => "ms-settings:sound",
            PermissionKind::ScreenRecording => "ms-settings:privacy-screen-capture",
        };
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", page])
            .spawn();
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = kind;
}

#[cfg(target_os = "macos")]
mod mac {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGPreflightScreenCaptureAccess() -> bool;
        fn CGRequestScreenCaptureAccess() -> bool;
    }

    pub(super) fn screen_recording_granted() -> bool {
        // These CoreGraphics APIs are provided by macOS and have no pointers or ownership concerns.
        unsafe { CGPreflightScreenCaptureAccess() }
    }

    pub(super) fn request_screen_recording() -> bool {
        // The request may show Apple's system prompt; the user can also use the Settings action.
        unsafe { CGRequestScreenCaptureAccess() }
    }

    use block2::RcBlock;
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, Bool};
    use objc2_foundation::NSString;
    use tokio::sync::oneshot;

    use crate::api::PermissionState;

    #[link(name = "AVFoundation", kind = "framework")]
    unsafe extern "C" {}

    /// `AVMediaTypeAudio`.
    fn audio_media_type() -> objc2::rc::Retained<NSString> {
        NSString::from_str("soun")
    }

    pub fn microphone_state() -> PermissionState {
        let Some(class) = AnyClass::get(c"AVCaptureDevice") else {
            return PermissionState::NotDetermined;
        };
        let media = audio_media_type();
        // AVAuthorizationStatus: 0 not determined, 1 restricted, 2 denied, 3 authorized.
        let status: isize = unsafe { msg_send![class, authorizationStatusForMediaType: &*media] };
        match status {
            3 => PermissionState::Granted,
            1 | 2 => PermissionState::Denied,
            _ => PermissionState::NotDetermined,
        }
    }

    pub async fn request_microphone() -> bool {
        // The Objective-C objects must be gone before the first `.await` (they are not `Send`).
        let rx = {
            let Some(class) = AnyClass::get(c"AVCaptureDevice") else {
                return false;
            };
            let (tx, rx) = oneshot::channel::<bool>();
            let tx = std::sync::Mutex::new(Some(tx));
            let block = RcBlock::new(move |granted: Bool| {
                if let Some(tx) = tx.lock().ok().and_then(|mut t| t.take()) {
                    let _ = tx.send(granted.as_bool());
                }
            });
            let media = audio_media_type();
            let _: () = unsafe {
                msg_send![class, requestAccessForMediaType: &*media, completionHandler: &*block]
            };
            rx
        };
        rx.await.unwrap_or(false)
    }
}

/// The system's own record of permissions. The library is private, so every call may be missing.
#[cfg(target_os = "macos")]
mod tcc {
    use std::ffi::{CStr, c_char, c_int, c_void};

    use block2::{Block, RcBlock};
    use objc2::rc::Retained;
    use objc2::runtime::Bool;
    use objc2_foundation::NSString;

    use crate::api::PermissionState;

    const LIBRARY: &CStr = c"/System/Library/PrivateFrameworks/TCC.framework/Versions/A/TCC";
    const RTLD_NOW: c_int = 2;

    unsafe extern "C" {
        fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
        fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    type Preflight = unsafe extern "C" fn(*const NSString, *const c_void) -> c_int;
    type Request = unsafe extern "C" fn(*const NSString, *const c_void, *const Block<dyn Fn(Bool)>);

    fn function(name: &CStr) -> Option<*mut c_void> {
        // SAFETY: both strings end with a zero byte, a missing library or function gives null.
        let found = unsafe {
            let library = dlopen(LIBRARY.as_ptr(), RTLD_NOW);
            if library.is_null() {
                return None;
            }
            dlsym(library, name.as_ptr())
        };
        (!found.is_null()).then_some(found)
    }

    fn service() -> Retained<NSString> {
        NSString::from_str("kTCCServiceAudioCapture")
    }

    pub fn system_audio_state() -> Option<PermissionState> {
        let preflight = function(c"TCCAccessPreflight")?;
        // SAFETY: the function takes a service name (`NSString` is a `CFString`) and no options.
        let answer = unsafe {
            let preflight = std::mem::transmute::<*mut c_void, Preflight>(preflight);
            preflight(&*service(), std::ptr::null())
        };
        Some(match answer {
            0 => PermissionState::Granted,
            1 => PermissionState::Denied,
            _ => PermissionState::NotDetermined,
        })
    }

    pub fn request_system_audio() {
        if system_audio_state() != Some(PermissionState::NotDetermined) {
            return;
        }
        let Some(request) = function(c"TCCAccessRequest") else {
            return;
        };
        let answered = RcBlock::new(|granted: Bool| {
            tracing::info!(granted = granted.as_bool(), "system audio permission");
        });
        // SAFETY: as above, and the system keeps its own copy of the block.
        unsafe {
            let request = std::mem::transmute::<*mut c_void, Request>(request);
            request(&*service(), std::ptr::null(), &*answered);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn microphone_status_query_works_without_prompting() {
        let state = microphone_state();
        eprintln!("microphone permission: {state:?}");
        assert!(matches!(
            state,
            PermissionState::Granted | PermissionState::Denied | PermissionState::NotDetermined
        ));
    }
}
