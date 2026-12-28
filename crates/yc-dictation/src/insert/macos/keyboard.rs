use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicU16, Ordering};
use std::time::{Duration, Instant};

use objc2::MainThreadMarker;
use objc2_foundation::NSProcessInfo;

use super::pause;
use crate::insert::Access;

const HID_TAP: u32 = 0;
const COMBINED_STATE: i32 = 0;
const COMMAND: u64 = 1 << 20;
const COMMAND_KEY: u16 = 55;
const RETURN_KEY: u16 = 36;
const ANSI_V: u16 = 9;
/// ⌘, ⇧, ⌥, ⌃.
const MODIFIERS: u64 = COMMAND | 1 << 17 | 1 << 19 | 1 << 18;
/// One event carries at most this many UTF-16 units.
const UNITS: usize = 20;

const KEY_DISPLAY: u16 = 3;
const COMMAND_STATE: u32 = 1;
const NO_DEAD_KEYS: u32 = 1;

/// The key that types "v" with ⌘ held.
static PASTE_KEY: AtomicU16 = AtomicU16::new(ANSI_V);

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn CGEventCreateKeyboardEvent(source: *const c_void, key: u16, down: bool) -> *mut c_void;
    fn CGEventSetFlags(event: *mut c_void, flags: u64);
    fn CGEventKeyboardSetUnicodeString(event: *mut c_void, length: usize, text: *const u16);
    fn CGEventPost(tap: u32, event: *mut c_void);
    safe fn CGEventSourceFlagsState(state: i32) -> u64;
    safe fn CGPreflightPostEventAccess() -> bool;
    safe fn CGRequestPostEventAccess() -> bool;
    safe fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
    static kAXTrustedCheckOptionPrompt: *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(value: *const c_void);
    fn CFDataGetBytePtr(data: *const c_void) -> *const u8;
    fn CFDictionaryCreate(
        allocator: *const c_void,
        keys: *const *const c_void,
        values: *const *const c_void,
        count: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> *const c_void;
    static kCFBooleanTrue: *const c_void;
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn TISCopyCurrentKeyboardLayoutInputSource() -> *const c_void;
    fn TISCopyCurrentASCIICapableKeyboardLayoutInputSource() -> *const c_void;
    fn TISGetInputSourceProperty(source: *const c_void, key: *const c_void) -> *const c_void;
    static kTISPropertyUnicodeKeyLayoutData: *const c_void;
    safe fn LMGetKbdType() -> u8;
    fn UCKeyTranslate(
        layout: *const u8,
        key: u16,
        action: u16,
        modifiers: u32,
        keyboard: u32,
        options: u32,
        dead_keys: *mut u32,
        most: usize,
        length: *mut usize,
        text: *mut u16,
    ) -> i32;
}

/// macOS 27.3 separated the right to press keys from the rest of Accessibility.
fn presses_apart() -> bool {
    let version = NSProcessInfo::processInfo().operatingSystemVersion();
    (version.majorVersion, version.minorVersion) >= (27, 3)
}

pub fn access() -> Access {
    if AXIsProcessTrusted() && (!presses_apart() || CGPreflightPostEventAccess()) {
        Access::Granted
    } else {
        Access::Missing
    }
}

pub fn request_access() {
    // SAFETY: a dictionary of two constants, released after use.
    unsafe {
        let options = CFDictionaryCreate(
            ptr::null(),
            &kAXTrustedCheckOptionPrompt,
            &kCFBooleanTrue,
            1,
            &raw const kCFTypeDictionaryKeyCallBacks,
            &raw const kCFTypeDictionaryValueCallBacks,
        );
        let trusted = AXIsProcessTrustedWithOptions(options);
        CFRelease(options);
        if trusted && presses_apart() {
            CGRequestPostEventAccess();
        }
    }
}

pub fn refresh_layout() {
    if MainThreadMarker::new().is_none() {
        return;
    }
    // SAFETY: these calls belong to the main thread, which was just checked.
    let key = unsafe {
        key_typing_v(TISCopyCurrentKeyboardLayoutInputSource())
            .or_else(|| key_typing_v(TISCopyCurrentASCIICapableKeyboardLayoutInputSource()))
    };
    PASTE_KEY.store(key.unwrap_or(ANSI_V), Ordering::Relaxed);
}

/// # Safety
/// Takes ownership of `source`; main thread only.
unsafe fn key_typing_v(source: *const c_void) -> Option<u16> {
    if source.is_null() {
        return None;
    }
    // SAFETY: the layout data lives as long as its source, which is released last.
    unsafe {
        let data = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData);
        let key = (!data.is_null())
            .then(|| CFDataGetBytePtr(data))
            .and_then(|layout| {
                (0..128).find(|&key| {
                    let (mut dead, mut length, mut text) = (0, 0, [0u16; 4]);
                    let status = UCKeyTranslate(
                        layout,
                        key,
                        KEY_DISPLAY,
                        COMMAND_STATE,
                        u32::from(LMGetKbdType()),
                        NO_DEAD_KEYS,
                        &mut dead,
                        text.len(),
                        &mut length,
                        text.as_mut_ptr(),
                    );
                    status == 0 && length == 1 && text[0] == u16::from(b'v')
                })
            });
        CFRelease(source);
        key
    }
}

/// The key of the shortcut may still be on its way up; held modifiers would change ⌘V.
pub fn wait_for_modifiers() {
    let patience = Instant::now() + Duration::from_millis(400);
    while CGEventSourceFlagsState(COMBINED_STATE) & MODIFIERS != 0 && Instant::now() < patience {
        pause(5);
    }
}

pub fn paste() {
    let key = PASTE_KEY.load(Ordering::Relaxed);
    let steps = [
        (COMMAND_KEY, true, COMMAND),
        (key, true, COMMAND),
        (key, false, COMMAND),
        (COMMAND_KEY, false, 0),
    ];
    for (key, down, flags) in steps {
        post(key, down, flags, &[]);
        pause(3);
    }
}

pub fn type_text(text: &str) {
    let mut units = Vec::with_capacity(UNITS);
    for letter in text.chars() {
        if letter == '\n' || units.len() + letter.len_utf16() > UNITS {
            type_units(&mut units);
        }
        if letter == '\n' {
            post(RETURN_KEY, true, 0, &[]);
            post(RETURN_KEY, false, 0, &[]);
        } else {
            units.extend_from_slice(letter.encode_utf16(&mut [0; 2]));
        }
    }
    type_units(&mut units);
}

pub fn type_slowly(text: &str) {
    for letter in text.chars() {
        type_text(letter.encode_utf8(&mut [0; 4]));
        pause(4);
    }
}

fn type_units(units: &mut Vec<u16>) {
    if !units.is_empty() {
        post(0, true, 0, units);
        post(0, false, 0, units);
        units.clear();
    }
}

fn post(key: u16, down: bool, flags: u64, text: &[u16]) {
    // SAFETY: the event is created, used and released here.
    unsafe {
        let event = CGEventCreateKeyboardEvent(ptr::null(), key, down);
        if event.is_null() {
            return;
        }
        CGEventSetFlags(event, flags);
        if !text.is_empty() {
            CGEventKeyboardSetUnicodeString(event, text.len(), text.as_ptr());
        }
        CGEventPost(HID_TAP, event);
        CFRelease(event);
    }
}
