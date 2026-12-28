use std::path::{Path, PathBuf};

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

use crate::AppKind;

const MOST: usize = 5000;

/// A text that was dictated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub text: String,
    /// The app it went to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    pub at: DateTime<Utc>,
}

impl Entry {
    pub(crate) fn new(text: String, app: Option<&AppKind>) -> Self {
        Self {
            id: uuid::Uuid::now_v7().to_string(),
            text,
            app: app.map(|app| app.name.clone()),
            at: Utc::now(),
        }
    }
}

/// The dictated texts, the newest first.
pub struct History {
    path: PathBuf,
    entries: Vec<Entry>,
    keep_days: Option<u32>,
    /// The last text, kept for pasting again even when the history is off.
    last: Option<String>,
}

impl History {
    pub fn open(path: PathBuf, keep_days: Option<u32>) -> Self {
        let entries: Vec<Entry> = std::fs::read(&path)
            .ok()
            .and_then(|bytes| {
                serde_json::from_slice(&bytes)
                    .inspect_err(|error| {
                        tracing::warn!("the dictation history is unreadable: {error}");
                        let _ = std::fs::rename(&path, path.with_extension("json.broken"));
                    })
                    .ok()
            })
            .unwrap_or_default();
        let mut this = Self {
            path,
            last: entries.first().map(|entry| entry.text.clone()),
            entries,
            keep_days,
        };
        if this.expire() {
            this.save();
        }
        this
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn last(&self) -> Option<&str> {
        self.last.as_deref()
    }

    /// Forgets the text and gives it back in case it is wanted after all.
    pub fn remove(&mut self, id: &str) -> Vec<Entry> {
        self.take(|entry| entry.id == id)
    }

    pub fn clear(&mut self) -> Vec<Entry> {
        self.take(|_| true)
    }

    /// Returns what was removed to its place.
    pub fn put_back(&mut self, entries: Vec<Entry>) {
        self.entries.extend(entries);
        self.entries
            .sort_by_key(|entry| std::cmp::Reverse(entry.at));
        self.last = self.entries.first().map(|entry| entry.text.clone());
        self.save();
    }

    fn take(&mut self, gone: impl Fn(&Entry) -> bool) -> Vec<Entry> {
        let (removed, kept) = std::mem::take(&mut self.entries)
            .into_iter()
            .partition(gone);
        self.entries = kept;
        self.last = self.entries.first().map(|entry| entry.text.clone());
        self.save();
        removed
    }

    pub(crate) fn keep(&mut self, days: Option<u32>) {
        self.keep_days = days;
        if self.expire() {
            self.save();
        }
    }

    pub(crate) fn add(&mut self, entry: Entry) {
        self.last = Some(entry.text.clone());
        self.entries.insert(0, entry);
        self.expire();
        self.save();
    }

    /// Drops what is too old; tells whether something was.
    fn expire(&mut self) -> bool {
        let before = self.entries.len();
        if let Some(days) = self.keep_days {
            let oldest = Utc::now() - Duration::days(i64::from(days));
            self.entries.retain(|entry| days > 0 && entry.at >= oldest);
        }
        self.entries.truncate(MOST);
        self.entries.len() != before
    }

    fn save(&self) {
        if let Err(error) = write(&self.path, &self.entries) {
            tracing::warn!("the dictation history was not saved: {error}");
        }
    }
}

fn write(path: &Path, entries: &[Entry]) -> std::io::Result<()> {
    if entries.is_empty() {
        return match std::fs::remove_file(path) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        };
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let draft = path.with_extension("json.tmp");
    std::fs::write(&draft, serde_json::to_vec(entries)?)?;
    std::fs::rename(draft, path)
}
