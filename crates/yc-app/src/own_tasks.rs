//! Tasks the user made themselves, from a dictated text rather than from a call.

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use yc_core::Result;

use crate::api::TaskItem;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OwnTask {
    /// The dictated text it was made from.
    id: String,
    text: String,
    /// Where that text went: "Telegram".
    source: String,
    at: DateTime<Utc>,
    #[serde(default)]
    done: bool,
}

/// The newest first.
#[derive(Default)]
pub struct OwnTasks {
    path: Option<PathBuf>,
    tasks: Vec<OwnTask>,
}

impl OwnTasks {
    pub fn open(path: PathBuf) -> Self {
        let tasks = std::fs::read(&path)
            .ok()
            .and_then(|bytes| {
                serde_json::from_slice(&bytes)
                    .inspect_err(|error| {
                        tracing::warn!("the user's own tasks are unreadable: {error}");
                        let _ = std::fs::rename(&path, path.with_extension("json.broken"));
                    })
                    .ok()
            })
            .unwrap_or_default();
        Self {
            path: Some(path),
            tasks,
        }
    }

    pub fn add(&mut self, id: String, text: String, source: String) -> Result<()> {
        if self.tasks.iter().any(|task| task.id == id) {
            return Ok(());
        }
        let task = OwnTask {
            id,
            text,
            source,
            at: Utc::now(),
            done: false,
        };
        self.tasks.insert(0, task);
        self.save()
    }

    pub fn remove(&mut self, id: &str) -> Result<()> {
        self.tasks.retain(|task| task.id != id);
        self.save()
    }

    /// Marks the task; `false` when it is not one of these.
    pub fn set_done(&mut self, id: &str, done: bool) -> Result<bool> {
        let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) else {
            return Ok(false);
        };
        task.done = done;
        self.save()?;
        Ok(true)
    }

    pub fn list(&self, include_done: bool) -> Vec<TaskItem> {
        self.tasks
            .iter()
            .filter(|task| include_done || !task.done)
            .map(|task| TaskItem {
                meeting_id: task.id.clone(),
                meeting_title: task.source.clone(),
                started_at: task.at,
                index: 0,
                text: task.text.clone(),
                owner: Some("me".into()),
                due: None,
                at_ms: None,
                done: task.done,
                meeting_folder_id: None,
                meeting_favorite: false,
            })
            .collect()
    }

    fn save(&self) -> Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let draft = path.with_extension("json.tmp");
        std::fs::write(
            &draft,
            serde_json::to_vec_pretty(&self.tasks).map_err(std::io::Error::from)?,
        )?;
        std::fs::rename(draft, path)?;
        Ok(())
    }
}
