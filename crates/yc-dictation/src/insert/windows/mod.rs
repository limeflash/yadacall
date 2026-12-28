mod clipboard;

use std::path::PathBuf;
use std::ptr;
use std::thread;
use std::time::Duration;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, VK_V,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GUITHREADINFO, GetClassNameW, GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId,
};
use yc_core::Result;

use super::{Access, Placement};
use crate::AppKind;
use clipboard::Clipboard;

const RESTORE_AFTER: Duration = Duration::from_millis(500);
/// Remote desktops copy the clipboard to the other computer first.
const REMOTE: [&str; 4] = ["mstsc", "msrdc", "horizon-client", "vmware-view"];
const REMOTE_BEFORE: Duration = Duration::from_millis(400);
const REMOTE_AFTER: Duration = Duration::from_secs(3);
/// The desktop and the taskbar have no text field.
const SHELL: [&str; 4] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
];

pub fn access() -> Access {
    Access::Granted
}

pub fn request_access() {}

pub fn refresh_layout() {}

pub fn before_cursor() -> Option<char> {
    None
}

pub fn front_app() -> Option<AppKind> {
    // SAFETY: plain queries; the process handle is closed right after use.
    let path = unsafe {
        let mut process = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut process);
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if handle.is_null() {
            return None;
        }
        let mut path = [0u16; 1024];
        let mut length = path.len() as u32;
        let known = QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut length);
        CloseHandle(handle);
        if known == 0 {
            return None;
        }
        PathBuf::from(String::from_utf16_lossy(&path[..length as usize]))
    };
    let id = path.file_stem()?.to_string_lossy().into_owned();
    Some(AppKind {
        name: crate::polish::capitalized(&id),
        id,
    })
}

/// Whether the window in front can take text at all.
fn takes_text() -> bool {
    // SAFETY: plain queries with buffers of the stated size.
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null() {
            return false;
        }
        let mut class = [0u16; 64];
        let length = GetClassNameW(window, class.as_mut_ptr(), class.len() as i32).max(0);
        let class = String::from_utf16_lossy(&class[..length as usize]);
        let mut info = GUITHREADINFO {
            cbSize: size_of::<GUITHREADINFO>() as u32,
            ..std::mem::zeroed()
        };
        let known = GetGUIThreadInfo(GetWindowThreadProcessId(window, ptr::null_mut()), &mut info);
        !SHELL.contains(&class.as_str()) && (known == 0 || !info.hwndFocus.is_null())
    }
}

/// Windows drops keys sent to a program that runs with more rights, and says nothing about it.
fn takes_our_keys() -> bool {
    // SAFETY: plain queries; the handles are closed right after use.
    unsafe {
        let mut process = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut process);
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if handle.is_null() {
            return false;
        }
        let theirs = is_elevated(handle);
        CloseHandle(handle);
        theirs == Some(false) || is_elevated(GetCurrentProcess()) == Some(true)
    }
}

/// `None` when Windows does not tell.
///
/// # Safety
/// `process` is a live handle that allows queries.
unsafe fn is_elevated(process: HANDLE) -> Option<bool> {
    // SAFETY: a structure of the stated size; the token is closed right after use.
    unsafe {
        let mut token = ptr::null_mut();
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let size = size_of::<TOKEN_ELEVATION>() as u32;
        let known = GetTokenInformation(
            token,
            TokenElevation,
            ptr::from_mut(&mut elevation).cast(),
            size,
            &mut 0,
        );
        CloseHandle(token);
        (known != 0).then_some(elevation.TokenIsElevated != 0)
    }
}

#[derive(Default)]
pub struct Inserter {
    clipboard: Clipboard,
}

impl Inserter {
    pub fn insert(&mut self, text: &str) -> Result<Placement> {
        if !takes_text() || !takes_our_keys() {
            return self.keep(text);
        }
        let remote = front_app().is_some_and(|app| {
            REMOTE
                .iter()
                .any(|known| app.id.eq_ignore_ascii_case(known))
        });
        let ours = self.clipboard.offer(text)?;
        if remote {
            thread::sleep(REMOTE_BEFORE);
        }
        release_modifiers();
        let pasted = press(&[
            (VK_CONTROL, true),
            (VK_V, true),
            (VK_V, false),
            (VK_CONTROL, false),
        ]);
        if !pasted {
            press(&[(VK_V, false), (VK_CONTROL, false)]);
            return self.keep(text);
        }
        let wait = if remote { REMOTE_AFTER } else { RESTORE_AFTER };
        self.clipboard.restore_after(wait, ours);
        Ok(Placement::Inserted)
    }

    pub fn keep(&mut self, text: &str) -> Result<Placement> {
        self.clipboard.keep(text)?;
        Ok(Placement::Copied)
    }
}

/// A shortcut's own modifiers would turn Ctrl+V into something else.
fn release_modifiers() {
    let held: Vec<_> = [VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .into_iter()
        // SAFETY: a plain query.
        .filter(|key| unsafe { GetAsyncKeyState(i32::from(*key)) } < 0)
        .map(|key| (key, false))
        .collect();
    press(&held);
}

/// Whether Windows took all the keys.
fn press(keys: &[(u16, bool)]) -> bool {
    if keys.is_empty() {
        return true;
    }
    let inputs: Vec<INPUT> = keys
        .iter()
        .map(|&(key, down)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    wScan: 0,
                    dwFlags: if down { 0 } else { KEYEVENTF_KEYUP },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        })
        .collect();
    // SAFETY: initialised structures, their number and size.
    let sent = unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            size_of::<INPUT>() as i32,
        )
    };
    sent as usize == inputs.len()
}
