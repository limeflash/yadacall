use std::cell::RefCell;
use std::ptr;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::thread;

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VK_LCONTROL, VK_LMENU, VK_LWIN, VK_RCONTROL, VK_RMENU, VK_RWIN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, KillTimer, LLKHF_INJECTED, MSG,
    PostThreadMessageW, SetTimer, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_QUIT, WM_SYSKEYDOWN, WM_TIMER,
};

use super::{Lone, Modifier, Side};
use crate::gesture::Key;

/// An unassigned key: pressed before Alt or Win goes up, it keeps the menu closed.
const MASK_KEY: u16 = 0xE8;
/// The lock screen and system prompts swallow the release, so a held key is looked at this often.
const CHECK_MS: u32 = 250;

struct Context {
    codes: &'static [u16],
    down: bool,
    menu: bool,
    timer: usize,
    on_key: Box<dyn Fn(Key) + Send>,
}

thread_local! {
    static CONTEXT: RefCell<Option<Context>> = const { RefCell::new(None) };
}

fn codes(lone: Lone) -> &'static [u16] {
    match (lone.modifier, lone.side) {
        (Modifier::Alt, Side::Any) => &[VK_LMENU, VK_RMENU],
        (Modifier::Alt, Side::Left) => &[VK_LMENU],
        (Modifier::Alt, Side::Right) => &[VK_RMENU],
        (Modifier::Ctrl, Side::Any) => &[VK_LCONTROL, VK_RCONTROL],
        (Modifier::Ctrl, Side::Left) => &[VK_LCONTROL],
        (Modifier::Ctrl, Side::Right) => &[VK_RCONTROL],
        (Modifier::Super, Side::Any) => &[VK_LWIN, VK_RWIN],
        (Modifier::Super, Side::Left) => &[VK_LWIN],
        (Modifier::Super, Side::Right) => &[VK_RWIN],
        (Modifier::Fn, _) => &[],
    }
}

unsafe extern "system" fn on_event(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: Windows passes a valid structure with this code.
        let event = unsafe { &*(data as *const KBDLLHOOKSTRUCT) };
        if event.flags & LLKHF_INJECTED == 0 {
            let down = matches!(message as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            CONTEXT.with_borrow_mut(|context| {
                if let Some(context) = context {
                    context.on(event.vkCode as u16, down);
                }
            });
        }
    }
    // SAFETY: forwards exactly what was received.
    unsafe { CallNextHookEx(ptr::null_mut(), code, message, data) }
}

impl Context {
    fn on(&mut self, key: u16, down: bool) {
        let ours = self.codes.contains(&key);
        match (ours, down) {
            (true, true) if !self.down => {
                self.down = true;
                // SAFETY: a timer of this thread, stopped on release.
                self.timer = unsafe { SetTimer(ptr::null_mut(), 0, CHECK_MS, None) };
                (self.on_key)(Key::Down);
            }
            (true, false) if self.down => {
                if self.menu {
                    press_mask();
                }
                self.release();
            }
            (false, true) if self.down => (self.on_key)(Key::Other),
            _ => {}
        }
    }

    fn release(&mut self) {
        self.down = false;
        // SAFETY: the timer set on the press.
        unsafe { KillTimer(ptr::null_mut(), self.timer) };
        (self.on_key)(Key::Up);
    }

    fn check(&mut self) {
        // SAFETY: a plain query.
        let is_held = |key: &u16| unsafe { GetAsyncKeyState(i32::from(*key)) } < 0;
        if self.down && !self.codes.iter().any(is_held) {
            self.release();
        }
    }
}

fn press_mask() {
    let key = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: MASK_KEY,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let keys = [key(0), key(KEYEVENTF_KEYUP)];
    // SAFETY: two initialised structures and their size.
    unsafe { SendInput(2, keys.as_ptr(), size_of::<INPUT>() as i32) };
}

pub struct Listener {
    thread: Option<u32>,
}

impl Listener {
    pub fn start(lone: Lone, on_key: Box<dyn Fn(Key) + Send>) -> Self {
        let (ready, started) = sync_channel(1);
        let spawned = thread::Builder::new()
            .name("yc-dictation-key".into())
            .spawn(move || listen(lone, on_key, &ready));
        if let Err(error) = spawned {
            tracing::error!("the dictation key is not watched: {error}");
        }
        Self {
            thread: started.recv().ok(),
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        if let Some(thread) = self.thread {
            // SAFETY: posting to a thread that has ended only fails.
            unsafe { PostThreadMessageW(thread, WM_QUIT, 0, 0) };
        }
    }
}

fn listen(lone: Lone, on_key: Box<dyn Fn(Key) + Send>, ready: &SyncSender<u32>) {
    CONTEXT.set(Some(Context {
        codes: codes(lone),
        down: false,
        menu: matches!(lone.modifier, Modifier::Alt | Modifier::Super),
        timer: 0,
        on_key,
    }));
    // SAFETY: the hook procedure is a static function and this thread runs a message loop.
    unsafe {
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_event), ptr::null_mut(), 0);
        if hook.is_null() {
            tracing::warn!("Windows did not let the dictation key be watched");
            return;
        }
        let mut message: MSG = std::mem::zeroed();
        let _ = ready.send(GetCurrentThreadId());
        while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {
            if message.message == WM_TIMER {
                CONTEXT.with_borrow_mut(|context| {
                    if let Some(context) = context {
                        context.check();
                    }
                });
            }
        }
        UnhookWindowsHookEx(hook);
    }
}
