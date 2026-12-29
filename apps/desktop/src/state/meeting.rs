use std::collections::BTreeMap;
use std::path::PathBuf;

use rune::{TextEdit, Tx};
use rune_headless::MenuState;
use yc_app::api::{ExportFormat, MeetingDetail, SummaryMode, UiLanguage};
use yc_core::meeting::{Bookmark, Meeting};
use yc_core::transcript::{SPEAKER_ME, SPEAKER_THEM};

use super::State;
use super::playback::Playback;
use crate::format;
use crate::screens::Route;

pub const TITLE_FIELD: &str = "title-field";
pub const SEARCH_FIELD: &str = "search-field";
const NOTE_REACH_MS: u64 = 15_000;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum MeetingTab {
    #[default]
    Summary,
    Transcript,
}

/// The meeting on screen.
#[derive(Default)]
pub struct OpenMeeting {
    pub id: String,
    pub detail: Option<MeetingDetail>,
    pub tab: MeetingTab,
    pub voices: Vec<Voice>,
    pub rows: Vec<Row>,
    pub playback: Playback,
    pub menu: MenuState,
    pub people_open: bool,
    pub rebuilding: bool,
    pub confirm_delete: bool,
    /// The title being edited.
    pub title: Option<TextEdit>,
    /// The bookmark being renamed.
    pub mark: Option<(String, TextEdit)>,
    pub search: Option<Search>,
    pub naming: Vec<Naming>,
    pub naming_open: bool,
}

/// Someone who spoke, with their share of the talking.
pub struct Voice {
    pub key: String,
    pub name: Option<String>,
    pub percent: u32,
}

/// One line of the transcript screen.
pub struct Row {
    pub key: String,
    pub kind: RowKind,
}

#[derive(Clone, Copy)]
pub enum RowKind {
    Turn(usize),
    Mark(usize),
}

#[derive(Default)]
pub struct Search {
    pub query: TextEdit,
    pub hits: Vec<usize>,
    pub at: usize,
}

pub struct Naming {
    pub key: String,
    pub name: TextEdit,
    pub suggestions: Vec<String>,
}

impl OpenMeeting {
    fn show(&mut self, detail: MeetingDetail) {
        self.voices = voices(&detail);
        self.rows = rows(&detail);
        self.detail = Some(detail);
        self.find();
    }

    pub fn voice(&self, key: &str) -> Option<&Voice> {
        self.voices.iter().find(|voice| voice.key == key)
    }

    pub fn unnamed(&self) -> usize {
        self.voices
            .iter()
            .filter(|voice| voice.name.is_none())
            .count()
    }

    /// Whether a note was taken around this moment.
    pub fn noted_at(&self, at_ms: u64) -> bool {
        self.detail.as_ref().is_some_and(|detail| {
            let marks = &detail.meeting.bookmarks;
            marks
                .iter()
                .any(|mark| mark.at_ms.abs_diff(at_ms) <= NOTE_REACH_MS)
        })
    }

    fn find(&mut self) {
        let (Some(search), Some(detail)) = (&mut self.search, &self.detail) else {
            return;
        };
        let query = search.query.text.trim().to_lowercase();
        search.hits.clear();
        if !query.is_empty() {
            let found = detail.turns.iter().enumerate();
            let found = found.filter(|(_, turn)| turn.text.to_lowercase().contains(&query));
            search.hits.extend(found.map(|(i, _)| i));
        }
        search.at = search.at.min(search.hits.len().saturating_sub(1));
    }

    fn turn_at(&self, at_ms: u64) -> Option<usize> {
        let turns = &self.detail.as_ref()?.turns;
        turns.iter().rposition(|turn| turn.start_ms <= at_ms)
    }
}

/// A colour slot: 0 is the user, 1–3 the first voices, 4 everyone else.
pub fn speaker_slot(key: &str) -> usize {
    match key {
        SPEAKER_ME => 0,
        SPEAKER_THEM => 1,
        _ => key
            .trim_start_matches(|c: char| !c.is_ascii_digit())
            .parse()
            .map_or(4, |n: usize| n.min(4)),
    }
}

pub fn speaker_name(meeting: &Meeting, key: &str, lang: UiLanguage) -> Option<String> {
    let fixed = match (key, lang) {
        (SPEAKER_ME, UiLanguage::Ru) => Some("Вы"),
        (SPEAKER_ME, UiLanguage::En) => Some("You"),
        _ => None,
    };
    if let Some(name) = fixed {
        return Some(name.to_owned());
    }
    given_name(meeting, key).or_else(|| {
        (key == SPEAKER_THEM).then(|| match lang {
            UiLanguage::Ru => "Собеседник".to_owned(),
            UiLanguage::En => "Other side".to_owned(),
        })
    })
}

/// The name a person gave this voice; the engine's "Спикер 2" doesn't count.
fn given_name(meeting: &Meeting, key: &str) -> Option<String> {
    let name = meeting
        .participants
        .iter()
        .find(|p| p.key == key)?
        .name
        .trim();
    let word = name
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .trim_end()
        .to_lowercase();
    let placeholder = matches!(word.as_str(), "" | "спикер" | "speaker" | "гость" | "guest");
    (!placeholder).then(|| name.to_owned())
}

fn voices(detail: &MeetingDetail) -> Vec<Voice> {
    let mut spoken = BTreeMap::<(usize, &str), u64>::new();
    for turn in &detail.turns {
        let key = (speaker_slot(&turn.speaker), turn.speaker.as_str());
        *spoken.entry(key).or_default() += turn.end_ms.saturating_sub(turn.start_ms);
    }
    let total = spoken.values().sum::<u64>().max(1);
    spoken
        .into_iter()
        .map(|((_, key), ms)| Voice {
            key: key.to_owned(),
            name: match key {
                SPEAKER_ME | SPEAKER_THEM => {
                    Some(given_name(&detail.meeting, key).unwrap_or_default())
                }
                _ => given_name(&detail.meeting, key),
            },
            percent: ((ms * 100 + total / 2) / total) as u32,
        })
        .collect()
}

fn rows(detail: &MeetingDetail) -> Vec<Row> {
    let marks = &detail.meeting.bookmarks;
    let mut order: Vec<(u64, bool, RowKind)> = Vec::with_capacity(detail.turns.len() + marks.len());
    order.extend(
        marks
            .iter()
            .enumerate()
            .map(|(i, m)| (m.at_ms, false, RowKind::Mark(i))),
    );
    order.extend(
        detail
            .turns
            .iter()
            .enumerate()
            .map(|(i, t)| (t.start_ms, true, RowKind::Turn(i))),
    );
    order.sort_by_key(|&(at, is_turn, _)| (at, is_turn));
    order
        .into_iter()
        .map(|(_, _, kind)| Row {
            key: match kind {
                RowKind::Turn(i) => turn_key(i),
                RowKind::Mark(i) => format!("mark-{}", marks[i].id),
            },
            kind,
        })
        .collect()
}

fn turn_key(index: usize) -> String {
    format!("turn-{index}")
}

impl State {
    pub fn open_meeting(&mut self, id: &str, at_ms: Option<u64>) {
        self.go(Route::Meeting);
        if self.meeting.id != id || self.meeting.detail.is_none() {
            self.meeting = OpenMeeting {
                id: id.to_owned(),
                ..OpenMeeting::default()
            };
        }
        if at_ms.is_some() {
            self.meeting.tab = MeetingTab::Transcript;
        }
        self.load_meeting(at_ms);
    }

    pub fn reload_meeting(&mut self) {
        self.load_meeting(None);
    }

    fn load_meeting(&mut self, at_ms: Option<u64>) {
        let id = self.meeting.id.clone();
        let asked = id.clone();
        self.request(
            move |api| async move { api.backend.get_meeting(&id).await },
            move |s, detail, tx| {
                if s.meeting.id != asked {
                    return;
                }
                if s.meeting.detail.is_none() || !s.meeting.playback.touched {
                    let end = detail.turns.last().map_or(0, |turn| turn.end_ms);
                    let length = detail.meeting.duration_ms.max(end);
                    s.meeting.playback = Playback::new(detail.audio_path.as_ref(), length);
                    if let Some(path) = detail.audio_path.clone() {
                        s.load_waveform(path);
                    }
                }
                s.meeting.show(detail);
                if let Some(at_ms) = at_ms {
                    s.jump(at_ms, tx);
                }
            },
        );
    }

    /// Shows a moment of the transcript and plays from it.
    pub fn jump(&mut self, at_ms: u64, tx: &mut Tx) {
        self.meeting.tab = MeetingTab::Transcript;
        self.play_from(at_ms);
        if let Some(turn) = self.meeting.turn_at(at_ms) {
            tx.scroll_center(turn_key(turn));
        }
    }

    pub fn start_rename(&mut self, tx: &mut Tx) {
        if let Some(detail) = &self.meeting.detail {
            self.meeting.title = Some(TextEdit::new(detail.meeting.title.clone()));
            tx.focus_when_shown(TITLE_FIELD, false);
        }
    }

    pub fn finish_rename(&mut self) {
        let Some(title) = self.meeting.title.take() else {
            return;
        };
        let title = title.text.trim().to_owned();
        let Some(detail) = &mut self.meeting.detail else {
            return;
        };
        if title.is_empty() || title == detail.meeting.title {
            return;
        }
        detail.meeting.title.clone_from(&title);
        let id = self.meeting.id.clone();
        self.request(
            move |api| async move { api.backend.rename_meeting(&id, &title).await },
            |s, (), _| s.refresh_library(),
        );
    }

    pub fn open_search(&mut self, tx: &mut Tx) {
        self.meeting.tab = MeetingTab::Transcript;
        self.meeting.search.get_or_insert_default();
        tx.focus_when_shown(SEARCH_FIELD, false);
    }

    pub fn search_changed(&mut self, tx: &mut Tx) {
        self.meeting.find();
        self.step_hit(0, tx);
    }

    /// Moves to another search hit, around the ends.
    pub fn step_hit(&mut self, by: isize, tx: &mut Tx) {
        if let Some(search) = self.meeting.search.as_mut().filter(|s| !s.hits.is_empty()) {
            let count = search.hits.len() as isize;
            search.at = (search.at as isize + by).rem_euclid(count) as usize;
            tx.scroll_center(turn_key(search.hits[search.at]));
        }
    }

    pub fn toggle_summary_task(&mut self, index: usize) {
        let summary = self
            .meeting
            .detail
            .as_mut()
            .and_then(|d| d.summary.as_mut());
        let Some(task) = summary.and_then(|summary| summary.tasks.get_mut(index)) else {
            return;
        };
        task.done = !task.done;
        let (id, done) = (self.meeting.id.clone(), task.done);
        self.request(
            move |api| async move { api.backend.set_task_done(&id, index, done).await },
            |s, (), _| s.refresh_library(),
        );
    }

    pub fn rebuild_summary(&mut self) {
        if self.meeting.rebuilding {
            return;
        }
        if self.settings.summaries.mode == SummaryMode::Off {
            self.say(self.tr(
                "Итоги выключены в настройках",
                "Summaries are off in Settings",
            ));
            return;
        }
        self.meeting.rebuilding = true;
        self.meeting.tab = MeetingTab::Summary;
        let id = self.meeting.id.clone();
        let asked = id.clone();
        self.request(
            move |api| async move { Ok(api.backend.regenerate_summary(&id).await) },
            move |s, summary, _| {
                let open = s.meeting.id == asked;
                if open {
                    s.meeting.rebuilding = false;
                }
                match summary {
                    Ok(summary) => {
                        if let Some(detail) = s.meeting.detail.as_mut().filter(|_| open) {
                            detail.summary = Some(summary);
                        }
                        s.say(s.tr("Итоги пересобраны", "Summary rebuilt"));
                        s.refresh_library();
                    }
                    Err(error) => s.fail(&error),
                }
            },
        );
    }

    pub fn transcribe_again(&mut self) {
        let id = self.meeting.id.clone();
        self.request(
            move |api| async move { api.backend.meeting_retranscribe(&id).await },
            |s, (), _| {
                s.say(s.tr(
                    "Распознаю заново, это займёт несколько минут",
                    "Transcribing again, this takes a few minutes",
                ));
                s.reload_meeting();
                s.refresh_library();
            },
        );
    }

    pub fn export_meeting(&mut self) {
        let id = self.meeting.id.clone();
        self.request(
            move |api| async move { api.backend.export_meeting(&id, ExportFormat::Md).await },
            |s, path, _| {
                let saved = s.tr("Сохранено в Markdown", "Saved as Markdown");
                let show = s.tr("Показать", "Show");
                s.offer(saved, show, move |_, tx| reveal(PathBuf::from(path), tx));
            },
        );
    }

    pub fn copy_for_claude(&mut self, id: String) {
        self.request(
            move |api| async move { api.backend.copy_for_claude(&id).await },
            |s, text, tx| {
                tx.copy(text);
                s.say(s.tr(
                    "Расшифровка и итоги в буфере",
                    "Transcript and summary copied",
                ));
            },
        );
    }

    pub fn reveal_meeting(&self, tx: &mut Tx) {
        if let Some(detail) = self
            .meeting
            .detail
            .as_ref()
            .filter(|d| !d.dir_path.is_empty())
        {
            reveal(PathBuf::from(&detail.dir_path), tx);
        }
    }

    pub fn delete_meeting(&mut self) {
        self.meeting.confirm_delete = false;
        self.pause_playback();
        let id = self.meeting.id.clone();
        self.request(
            move |api| async move { api.backend.delete_meeting(&id).await },
            |s, (), _| {
                s.meeting = OpenMeeting::default();
                s.go(Route::Calls);
                s.refresh_library();
                s.say(s.tr("Звонок удалён", "Call deleted"));
            },
        );
    }

    pub fn open_naming(&mut self) {
        let Some(detail) = &self.meeting.detail else {
            return;
        };
        let voices = self
            .meeting
            .voices
            .iter()
            .filter(|voice| voice.key != SPEAKER_ME);
        self.meeting.naming = voices
            .map(|voice| Naming {
                key: voice.key.clone(),
                name: TextEdit::new(voice.name.clone().unwrap_or_default()),
                suggestions: suggestions(&detail.meeting, &voice.key),
            })
            .collect();
        self.meeting.naming_open = true;
    }

    pub fn save_names(&mut self) {
        self.meeting.naming_open = false;
        let changed: Vec<(String, String)> = std::mem::take(&mut self.meeting.naming)
            .into_iter()
            .map(|naming| (naming.key, naming.name.text.trim().to_owned()))
            .filter(|(key, name)| {
                let known = self
                    .meeting
                    .voice(key)
                    .and_then(|voice| voice.name.as_deref());
                !name.is_empty() && known != Some(name)
            })
            .collect();
        if changed.is_empty() {
            return;
        }
        let id = self.meeting.id.clone();
        self.request(
            move |api| async move {
                let mut merged = None;
                for (key, name) in changed {
                    let outcome = api.backend.rename_speaker(&id, &key, &name).await?;
                    merged = outcome.merged_into.map(|into| into.name).or(merged);
                }
                Ok(merged)
            },
            |s, merged, _| {
                if let Some(name) = merged {
                    let said = s.tr("Объединено с", "Merged with");
                    s.say(format!("{said} {name}"));
                }
                s.reload_meeting();
            },
        );
    }

    pub fn add_mark(&mut self, at_ms: u64, label: Option<String>) {
        let id = self.meeting.id.clone();
        self.request(
            move |api| async move { api.backend.add_bookmark(&id, at_ms, label).await },
            |s, mark: Bookmark, _| {
                let at = format::clock(std::time::Duration::from_millis(mark.at_ms));
                let said = s.tr("Закладка", "Bookmark");
                let name = s.tr("Назвать", "Name it");
                s.offer(format!("{said} {at}"), name, move |s, tx| {
                    s.edit_mark(&mark.id, tx)
                });
                s.reload_meeting();
            },
        );
    }

    pub fn edit_mark(&mut self, mark_id: &str, tx: &mut Tx) {
        let marks = self.meeting.detail.as_ref().map(|d| &d.meeting.bookmarks);
        let Some(mark) = marks.and_then(|marks| marks.iter().find(|m| m.id == mark_id)) else {
            return;
        };
        let label = TextEdit::new(mark.label.clone().unwrap_or_default());
        self.meeting.mark = Some((mark.id.clone(), label));
        self.meeting.tab = MeetingTab::Transcript;
        tx.scroll_center(format!("mark-{mark_id}"));
        tx.focus_when_shown("mark-field", false);
    }

    pub fn finish_mark(&mut self) {
        let Some((mark_id, label)) = self.meeting.mark.take() else {
            return;
        };
        let label = Some(label.text.trim().to_owned()).filter(|label| !label.is_empty());
        let id = self.meeting.id.clone();
        self.request(
            move |api| async move { api.backend.update_bookmark(&id, &mark_id, label).await },
            |s, _, _| s.reload_meeting(),
        );
    }

    pub fn remove_mark(&mut self, mark: Bookmark) {
        let (id, mark_id) = (self.meeting.id.clone(), mark.id);
        self.request(
            move |api| async move { api.backend.remove_bookmark(&id, &mark_id).await },
            move |s, (), _| {
                let said = s.tr("Закладка удалена", "Bookmark removed");
                let back = s.tr("Вернуть", "Undo");
                s.offer(said, back, move |s, _| s.add_mark(mark.at_ms, mark.label));
                s.reload_meeting();
            },
        );
    }
}

/// Names from the invitation: the likeliest for this voice first.
fn suggestions(meeting: &Meeting, key: &str) -> Vec<String> {
    let voice = meeting.participants.iter().find(|p| p.key == key);
    let likely = voice.map(|p| p.suggestions.clone()).unwrap_or_default();
    let invited = meeting
        .participant_hints
        .iter()
        .map(|hint| hint.name.clone());
    let mut names: Vec<String> = Vec::new();
    for name in likely.into_iter().chain(invited) {
        if !name.trim().is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    names.truncate(6);
    names
}

fn reveal(path: PathBuf, tx: &mut Tx) {
    if let Err(error) = tx.reveal_path(&path) {
        tracing::warn!(?error, "could not show the file");
    }
}
