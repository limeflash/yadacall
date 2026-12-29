use std::cell::Cell;
use std::ffi::c_void;
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::{Lone, Modifier, Side};
use crate::gesture::Key;

const SESSION_TAP: u32 = 1;
const HEAD: u32 = 0;
const LISTEN_ONLY: u32 = 1;
const KEYCODE_FIELD: u32 = 9;

const LEFT_MOUSE_DOWN: u32 = 1;
const RIGHT_MOUSE_DOWN: u32 = 3;
const KEY_DOWN: u32 = 10;
const FLAGS_CHANGED: u32 = 12;
const SCROLL: u32 = 22;
const TAP_TIMED_OUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED: u32 = 0xFFFF_FFFF;

/// A password field or a slow system can swallow the release, so a held key is looked at this often.
const CHECK: Duration = Duration::from_millis(250);
const FOREVER: f64 = 1e10;
const SESSION_STATE: i32 = 0;
const RUN_LOOP_EMPTY: i32 = 1;

/// How often a missing permission is checked again.
const RETRY: Duration = Duration::from_secs(2);

type Callback = unsafe extern "C" fn(*mut c_void, u32, *mut c_void, *mut c_void) -> *mut c_void;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn CGEventTapCreate(
        location: u32,
        place: u32,
        options: u32,
        events: u64,
        callback: Callback,
        context: *mut c_void,
    ) -> *mut c_void;
    fn CGEventTapEnable(tap: *mut c_void, enable: bool);
    fn CGEventGetFlags(event: *mut c_void) -> u64;
    fn CGEventGetIntegerValueField(event: *mut c_void, field: u32) -> i64;
    safe fn CGEventSourceFlagsState(state: i32) -> u64;
    safe fn AXIsProcessTrusted() -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: *mut c_void,
        order: isize,
    ) -> *mut c_void;
    fn CFMachPortInvalidate(port: *mut c_void);
    safe fn CFRunLoopGetCurrent() -> *mut c_void;
    fn CFRunLoopAddSource(run_loop: *mut c_void, source: *mut c_void, mode: *const c_void);
    fn CFRunLoopRunInMode(mode: *const c_void, seconds: f64, one_event: u8) -> i32;
    fn CFRunLoopStop(run_loop: *mut c_void);
    fn CFRetain(value: *const c_void) -> *const c_void;
    fn CFRelease(value: *const c_void);
    static kCFRunLoopCommonModes: *const c_void;
    static kCFRunLoopDefaultMode: *const c_void;
}

struct Context {
    codes: &'static [i64],
    mask: u64,
    /// The modifier's bit whatever the side.
    modifier: u64,
    down: Cell<bool>,
    pressed: Cell<Instant>,
    tap: Cell<*mut c_void>,
    on_key: Box<dyn Fn(Key) + Send>,
}

/// The key codes of the modifier and its bits in the event flags, one per side.
fn keys(lone: Lone) -> (&'static [i64], u64) {
    match (lone.modifier, lone.side) {
        (Modifier::Alt, Side::Any) => (&[58, 61], 0x60),
        (Modifier::Alt, Side::Left) => (&[58], 0x20),
        (Modifier::Alt, Side::Right) => (&[61], 0x40),
        (Modifier::Ctrl, Side::Any) => (&[59, 62], 0x2001),
        (Modifier::Ctrl, Side::Left) => (&[59], 0x1),
        (Modifier::Ctrl, Side::Right) => (&[62], 0x2000),
        (Modifier::Super, Side::Any) => (&[55, 54], 0x18),
        (Modifier::Super, Side::Left) => (&[55], 0x8),
        (Modifier::Super, Side::Right) => (&[54], 0x10),
        (Modifier::Fn, _) => (&[63], 0x0080_0000),
    }
}

fn any_side(modifier: Modifier) -> u64 {
    match modifier {
        Modifier::Ctrl => 0x4_0000,
        Modifier::Alt => 0x8_0000,
        Modifier::Super => 0x10_0000,
        Modifier::Fn => 0x80_0000,
    }
}

impl Context {
    /// The system's own state lags a little behind the press itself.
    fn check(&self) {
        if self.down.get()
            && self.pressed.get().elapsed() >= CHECK
            && CGEventSourceFlagsState(SESSION_STATE) & self.modifier == 0
        {
            self.down.set(false);
            (self.on_key)(Key::Up);
        }
    }
}

/// Every modifier: ⌘, ⇧, ⌥, ⌃ by side, and the globe key.
const ALL: u64 = 0x207F | 0x0080_0000;

unsafe extern "C" fn on_event(
    _: *mut c_void,
    kind: u32,
    event: *mut c_void,
    context: *mut c_void,
) -> *mut c_void {
    // SAFETY: the context outlives the run loop that calls this, on the same thread.
    let context = unsafe { &*context.cast::<Context>() };
    if matches!(kind, TAP_TIMED_OUT | TAP_DISABLED) {
        // SAFETY: the tap is alive while its run loop runs.
        unsafe { CGEventTapEnable(context.tap.get(), true) };
        return event;
    }
    if kind != FLAGS_CHANGED {
        if context.down.get() {
            (context.on_key)(Key::Other);
        }
        return event;
    }
    // SAFETY: plain reads of a live event.
    let (code, flags) = unsafe {
        (
            CGEventGetIntegerValueField(event, KEYCODE_FIELD),
            CGEventGetFlags(event),
        )
    };
    let ours = context.codes.contains(&code);
    let held = flags & context.mask != 0;
    let alone = flags & ALL & !context.mask == 0;
    match (ours, held, context.down.get()) {
        (true, true, false) if alone => {
            context.down.set(true);
            context.pressed.set(Instant::now());
            (context.on_key)(Key::Down);
        }
        (true, false, true) => {
            context.down.set(false);
            (context.on_key)(Key::Up);
        }
        (false, _, true) => (context.on_key)(Key::Other),
        _ => {}
    }
    event
}

pub struct Listener {
    stop: Arc<AtomicBool>,
    run_loop: Arc<AtomicPtr<c_void>>,
    thread: Option<JoinHandle<()>>,
}

impl Listener {
    pub fn start(lone: Lone, on_key: Box<dyn Fn(Key) + Send>) -> Self {
        let mut this = Self {
            stop: Arc::default(),
            run_loop: Arc::new(AtomicPtr::new(ptr::null_mut())),
            thread: None,
        };
        let (stop, run_loop) = (Arc::clone(&this.stop), Arc::clone(&this.run_loop));
        let started = thread::Builder::new()
            .name("yc-dictation-key".into())
            .spawn(move || {
                while !stop.load(Ordering::Acquire) && !AXIsProcessTrusted() {
                    thread::park_timeout(RETRY);
                }
                listen(lone, on_key, &stop, &run_loop);
            });
        match started {
            Ok(thread) => this.thread = Some(thread),
            Err(error) => tracing::error!("the dictation key is not watched: {error}"),
        }
        this
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let Some(thread) = self.thread.take() else {
            return;
        };
        thread.thread().unpark();
        // Stopping a run loop that is only about to run does nothing, hence the loop.
        while !thread.is_finished() {
            let run_loop = self.run_loop.load(Ordering::Acquire);
            if !run_loop.is_null() {
                // SAFETY: the run loop is retained until the release below.
                unsafe { CFRunLoopStop(run_loop) };
            }
            thread::sleep(Duration::from_millis(1));
        }
        let run_loop = self.run_loop.load(Ordering::Acquire);
        if !run_loop.is_null() {
            // SAFETY: gives up the reference `listen` took.
            unsafe { CFRelease(run_loop) };
        }
    }
}

fn listen(
    lone: Lone,
    on_key: Box<dyn Fn(Key) + Send>,
    stop: &AtomicBool,
    run_loop: &AtomicPtr<c_void>,
) {
    let (codes, mask) = keys(lone);
    let context = Box::new(Context {
        codes,
        mask,
        modifier: any_side(lone.modifier),
        down: Cell::new(false),
        pressed: Cell::new(Instant::now()),
        tap: Cell::new(ptr::null_mut()),
        on_key,
    });
    let events = [
        KEY_DOWN,
        FLAGS_CHANGED,
        LEFT_MOUSE_DOWN,
        RIGHT_MOUSE_DOWN,
        SCROLL,
    ]
    .into_iter()
    .fold(0u64, |mask, kind| mask | 1 << kind);
    // SAFETY: the context lives until the end of this function, after the tap is gone.
    let tap = unsafe {
        CGEventTapCreate(
            SESSION_TAP,
            HEAD,
            LISTEN_ONLY,
            events,
            on_event,
            ptr::from_ref(&*context).cast_mut().cast(),
        )
    };
    if tap.is_null() {
        tracing::warn!("macOS did not let the dictation key be watched");
        return;
    }
    context.tap.set(tap);
    // SAFETY: the tap and its source belong to this thread's run loop and are released once.
    unsafe {
        let source = CFMachPortCreateRunLoopSource(ptr::null(), tap, 0);
        if !source.is_null() {
            let current = CFRunLoopGetCurrent();
            CFRunLoopAddSource(current, source, kCFRunLoopCommonModes);
            run_loop.store(CFRetain(current).cast_mut(), Ordering::Release);
            while !stop.load(Ordering::Acquire) {
                let wait = if context.down.get() {
                    CHECK.as_secs_f64()
                } else {
                    FOREVER
                };
                if CFRunLoopRunInMode(kCFRunLoopDefaultMode, wait, 1) == RUN_LOOP_EMPTY {
                    break;
                }
                context.check();
            }
            CFRelease(source);
        }
        CGEventTapEnable(tap, false);
        CFMachPortInvalidate(tap);
        CFRelease(tap);
    }
}
