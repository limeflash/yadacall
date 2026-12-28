use std::ffi::{CString, c_char, c_void};
use std::fs;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::Mutex;

use objc2_app_kit::NSWorkspace;

const UTF8: u32 = 0x0800_0100;
const RANGE: u32 = 4;
/// An app that hangs must not hold the paste up.
const PATIENCE: f32 = 0.15;

#[repr(C)]
#[derive(Default)]
struct Range {
    location: isize,
    length: isize,
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    safe fn AXUIElementCreateSystemWide() -> *const c_void;
    fn AXUIElementSetMessagingTimeout(element: *const c_void, seconds: f32) -> i32;
    fn AXUIElementCopyAttributeValue(
        element: *const c_void,
        attribute: *const c_void,
        value: *mut *const c_void,
    ) -> i32;
    fn AXUIElementCopyParameterizedAttributeValue(
        element: *const c_void,
        attribute: *const c_void,
        parameter: *const c_void,
        value: *mut *const c_void,
    ) -> i32;
    fn AXValueGetValue(value: *const c_void, kind: u32, out: *mut c_void) -> bool;
    fn AXValueCreate(kind: u32, value: *const c_void) -> *const c_void;
    fn AXValueGetTypeID() -> usize;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(value: *const c_void);
    fn CFGetTypeID(value: *const c_void) -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFStringCreateWithCString(
        allocator: *const c_void,
        text: *const c_char,
        encoding: u32,
    ) -> *const c_void;
    fn CFStringGetLength(text: *const c_void) -> isize;
    fn CFStringGetCharacterAtIndex(text: *const c_void, index: isize) -> u16;
}

/// Releases a CoreFoundation value at the end of its scope.
struct Owned(*const c_void);

impl Owned {
    fn new(value: *const c_void) -> Option<Self> {
        (!value.is_null()).then_some(Self(value))
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the only owner of a value that is not null.
        unsafe { CFRelease(self.0) };
    }
}

fn name(text: &str) -> Option<Owned> {
    let text = CString::new(text).ok()?;
    // SAFETY: a valid C string.
    Owned::new(unsafe { CFStringCreateWithCString(ptr::null(), text.as_ptr(), UTF8) })
}

fn attribute(element: &Owned, attribute: &str) -> Option<Owned> {
    let attribute = name(attribute)?;
    let mut value = ptr::null();
    // SAFETY: live objects and a place for the answer.
    let status = unsafe { AXUIElementCopyAttributeValue(element.0, attribute.0, &mut value) };
    Owned::new(value).filter(|_| status == 0)
}

pub fn before_cursor() -> Option<char> {
    let system = Owned::new(AXUIElementCreateSystemWide())?;
    // SAFETY: a live element.
    unsafe { AXUIElementSetMessagingTimeout(system.0, PATIENCE) };
    let field = attribute(&system, "AXFocusedUIElement")?;
    // SAFETY: a live element.
    unsafe { AXUIElementSetMessagingTimeout(field.0, PATIENCE) };
    let selection = attribute(&field, "AXSelectedTextRange")?;
    let mut range = Range::default();
    // SAFETY: the type is checked before the value is read as a range.
    let known = unsafe {
        CFGetTypeID(selection.0) == AXValueGetTypeID()
            && AXValueGetValue(selection.0, RANGE, (&raw mut range).cast())
    };
    if !known || range.location < 1 {
        return None;
    }
    let one = Range {
        location: range.location - 1,
        length: 1,
    };
    // SAFETY: the value is copied out of a live structure.
    let one = Owned::new(unsafe { AXValueCreate(RANGE, (&raw const one).cast()) })?;
    let attribute = name("AXStringForRange")?;
    let mut text = ptr::null();
    // SAFETY: live objects and a place for the answer, whose type is checked before use.
    unsafe {
        let status =
            AXUIElementCopyParameterizedAttributeValue(field.0, attribute.0, one.0, &mut text);
        let text = Owned::new(text).filter(|_| status == 0)?;
        if CFGetTypeID(text.0) != CFStringGetTypeID() || CFStringGetLength(text.0) != 1 {
            return None;
        }
        char::from_u32(u32::from(CFStringGetCharacterAtIndex(text.0, 0)))
    }
}

/// The app scanned last: its process, bundle and answer.
static SCANNED: Mutex<Option<(i32, PathBuf, bool)>> = Mutex::new(None);

/// Chromium 155 and 156 may lose a ⌘V that comes right after a clipboard change.
pub fn drops_pastes() -> bool {
    let Some(app) = NSWorkspace::sharedWorkspace().frontmostApplication() else {
        return false;
    };
    let Some(bundle) = app.bundleURL().and_then(|url| url.path()) else {
        return false;
    };
    let (process, bundle) = (app.processIdentifier(), PathBuf::from(bundle.to_string()));
    let mut scanned = SCANNED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((known, at, answer)) = &*scanned
        && *known == process
        && *at == bundle
    {
        return *answer;
    }
    let answer = chromium_versions(&bundle).any(|version| matches!(version, 155 | 156));
    *scanned = Some((process, bundle, answer));
    answer
}

/// Chromium browsers keep their engine in `… Framework.framework/Versions/<a.b.c.d>`.
fn chromium_versions(bundle: &Path) -> impl Iterator<Item = u32> {
    fs::read_dir(bundle.join("Contents/Frameworks"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .ends_with("Framework.framework")
        })
        .filter_map(|entry| fs::read_dir(entry.path().join("Versions")).ok())
        .flatten()
        .flatten()
        .filter_map(|version| {
            let version = version.file_name();
            let parts: Vec<&str> = version.to_str()?.split('.').collect();
            (parts.len() == 4).then(|| parts[0].parse().ok()).flatten()
        })
}
