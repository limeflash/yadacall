use std::ptr;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use windows_sys::Win32::Foundation::GlobalFree;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData,
    GetClipboardSequenceNumber, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use yc_core::{Error, Result};

const TEXT: u32 = 13;
/// Another program may hold the clipboard for a moment.
const TRIES: u32 = 20;
const BETWEEN_TRIES: Duration = Duration::from_millis(10);
/// Keep the passing text out of the clipboard history and other devices.
const PASSING: [&str; 3] = [
    "ExcludeClipboardContentFromMonitorProcessing",
    "CanIncludeInClipboardHistory",
    "CanUploadToCloudClipboard",
];

/// Every format that is plain memory, as bytes.
type Snapshot = Vec<(u32, Vec<u8>)>;

/// What the person had on the clipboard before the first of several quick pastes.
#[derive(Default)]
struct Saved {
    snapshot: Snapshot,
    /// The clipboard's number after our last write.
    ours: Option<u32>,
}

#[derive(Default)]
pub struct Clipboard {
    saved: Arc<Mutex<Saved>>,
}

impl Clipboard {
    /// Puts the text on the clipboard for a paste and returns the clipboard's number.
    pub fn offer(&self, text: &str) -> Result<u32> {
        let mut saved = self.saved.lock().unwrap_or_else(|e| e.into_inner());
        let open = Open::new()?;
        if saved.ours != Some(number()) {
            saved.snapshot = open.read();
        }
        let mut formats = vec![(TEXT, utf16(text))];
        formats.extend(PASSING.map(|name| (named(name), vec![0; 4])));
        open.write(&formats).inspect_err(|_| {
            let _ = open.write(&saved.snapshot);
        })?;
        drop(open);
        let ours = number();
        saved.ours = Some(ours);
        Ok(ours)
    }

    /// Gives the person their clipboard back, unless something new is on it by then.
    pub fn restore_after(&self, wait: Duration, ours: u32) {
        let saved = Arc::clone(&self.saved);
        let restore = move || {
            thread::sleep(wait);
            let mut saved = saved.lock().unwrap_or_else(|e| e.into_inner());
            if saved.ours != Some(ours) {
                return;
            }
            let Saved { snapshot, .. } = std::mem::take(&mut *saved);
            let restored = Open::new().and_then(|open| {
                if number() == ours {
                    open.write(&snapshot)
                } else {
                    Ok(())
                }
            });
            if let Err(error) = restored {
                tracing::warn!("the clipboard was not restored: {error}");
            }
        };
        if let Err(error) = thread::Builder::new()
            .name("yc-clipboard".into())
            .spawn(restore)
        {
            tracing::warn!("the clipboard was not restored: {error}");
        }
    }

    /// Leaves the text on the clipboard as if it was copied.
    pub fn keep(&self, text: &str) -> Result<()> {
        *self.saved.lock().unwrap_or_else(|e| e.into_inner()) = Saved::default();
        Open::new()?.write(&[(TEXT, utf16(text))])
    }
}

/// The clipboard while this thread holds it.
struct Open;

impl Open {
    fn new() -> Result<Self> {
        for _ in 0..TRIES {
            // SAFETY: closed when the value goes away.
            if unsafe { OpenClipboard(ptr::null_mut()) } != 0 {
                return Ok(Self);
            }
            thread::sleep(BETWEEN_TRIES);
        }
        Err(refused("another program holds it"))
    }

    fn read(&self) -> Snapshot {
        let mut snapshot = Vec::new();
        let mut format = 0;
        loop {
            // SAFETY: the clipboard is open.
            format = unsafe { EnumClipboardFormats(format) };
            if format == 0 {
                return snapshot;
            }
            if is_memory(format)
                && let Some(bytes) = copied(format)
            {
                snapshot.push((format, bytes));
            }
        }
    }

    fn write(&self, formats: &[(u32, Vec<u8>)]) -> Result<()> {
        // SAFETY: the clipboard is open.
        if unsafe { EmptyClipboard() } == 0 {
            return Err(refused("it cannot be emptied"));
        }
        for (format, bytes) in formats {
            put(*format, bytes)?;
        }
        Ok(())
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: this thread opened it.
        unsafe { CloseClipboard() };
    }
}

fn copied(format: u32) -> Option<Vec<u8>> {
    // SAFETY: the clipboard is open and the format is global memory, locked while it is read.
    unsafe {
        let memory = GetClipboardData(format);
        if memory.is_null() {
            return None;
        }
        let start = GlobalLock(memory);
        if start.is_null() {
            return None;
        }
        let bytes = std::slice::from_raw_parts(start.cast::<u8>(), GlobalSize(memory)).to_vec();
        GlobalUnlock(memory);
        Some(bytes)
    }
}

fn put(format: u32, bytes: &[u8]) -> Result<()> {
    // SAFETY: the memory has room for the bytes and belongs to the clipboard once it is taken.
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1));
        if memory.is_null() {
            return Err(refused("no memory"));
        }
        let start = GlobalLock(memory);
        if start.is_null() {
            GlobalFree(memory);
            return Err(refused("no memory"));
        }
        ptr::copy_nonoverlapping(bytes.as_ptr(), start.cast::<u8>(), bytes.len());
        GlobalUnlock(memory);
        if SetClipboardData(format, memory).is_null() {
            GlobalFree(memory);
            return Err(refused("it did not take the data"));
        }
    }
    Ok(())
}

/// Bitmaps, palettes, metafiles and what only their owner can draw are handles, not memory; Windows
/// makes a bitmap again from its memory form.
fn is_memory(format: u32) -> bool {
    !matches!(
        format,
        2 | 3 | 9 | 14 | 0x80 | 0x82 | 0x83 | 0x8E | 0x200..=0x3FF
    )
}

fn number() -> u32 {
    // SAFETY: a plain query.
    unsafe { GetClipboardSequenceNumber() }
}

fn named(name: &str) -> u32 {
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: a string that ends with a zero.
    unsafe { RegisterClipboardFormatW(name.as_ptr()) }
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

fn refused(why: &str) -> Error {
    Error::Storage(format!("the clipboard: {why}"))
}
