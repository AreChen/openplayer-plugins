//! Host handles identify files. This module never opens paths, renames files,
//! or stores the browser's selected directory in the library.
use openplayer_plugin_sdk::{MediaList, MediaListItem, ToolRequest};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Default, Serialize, Deserialize)]
pub struct Library {
    pub items: Vec<Entry>,
    pub scan: Option<Progress>,
}

#[derive(Serialize, Deserialize)]
pub struct Progress {
    pub folder_key: u64,
    pub next: u32,
    pub total: u32,
}

#[derive(Serialize, Deserialize)]
pub struct Entry {
    pub media: MediaListItem,
    pub title: String,
    pub summary: String,
    pub course: bool,
    pub manual: bool,
    pub watched: bool,
}

pub fn clipped(value: &str, max: usize) -> String {
    value[..value.floor_char_boundary(max)]
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Fingerprint used only to offer the previous cursor after the user selects
/// the directory again. It never grants access or resolves a path.
pub fn folder_key(folder: &str) -> u64 {
    folder.bytes().fold(0xcbf29ce484222325, |hash, b| {
        (hash ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

fn file_title(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(title, _)| title)
}

/// Recognize S01E02 with any number of digits. Store the original file name,
/// so a manual title change cannot remove the episode from its season.
fn episode(name: &str) -> Option<(usize, usize, u32, u32)> {
    let bytes = name.as_bytes();
    for (start, &b) in bytes.iter().enumerate() {
        if !b.eq_ignore_ascii_case(&b's') {
            continue;
        }
        let mut p = start + 1;
        while bytes.get(p).is_some_and(u8::is_ascii_digit) {
            p += 1;
        }
        if p == start + 1 || !bytes.get(p).is_some_and(|c| c.eq_ignore_ascii_case(&b'e')) {
            continue;
        }
        let mut end = p + 1;
        while bytes.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }
        if let (Ok(season), Ok(number)) = (name[start + 1..p].parse(), name[p + 1..end].parse()) {
            return Some((start, end, season, number));
        }
    }
    None
}

impl Entry {
    fn new(media: MediaListItem) -> Self {
        let title = clipped(file_title(&media.name), 384);
        let lower = title.to_lowercase();
        let course = ["lesson", "lecture", "course", "课程", "课时", "讲座"]
            .iter()
            .any(|s| lower.contains(s));
        Self {
            media,
            title,
            summary: String::new(),
            manual: false,
            watched: false,
            course,
        }
    }
    pub fn in_progress(&self) -> bool {
        self.media.position_ms > 0 && !self.finished()
    }
    fn finished(&self) -> bool {
        self.watched
            || self.media.duration_ms > 0
                && self.media.position_ms >= self.media.duration_ms - self.media.duration_ms / 20
    }
    pub fn visible(&self) -> bool {
        self.course || self.finished()
    }
    pub fn public_title(&self) -> String {
        if self.visible() {
            return self.title.clone();
        }
        let name = file_title(&self.media.name);
        let end = episode(name).map_or(name.len(), |(_, end, _, _)| end);
        clipped(&name[..end], 384)
    }
    pub fn season(&self) -> Option<u32> {
        episode(&self.media.name).map(|(_, _, season, _)| season)
    }
    pub fn detail(&self, zh: bool) -> String {
        let status = match (self.finished(), self.in_progress(), self.course, zh) {
            (true, _, _, true) => "已看完",
            (true, _, _, false) => "Watched",
            (_, true, _, true) => "继续观看",
            (_, true, _, false) => "Continue",
            (_, _, true, true) => "课程",
            (_, _, true, false) => "Course",
            (_, _, _, true) => "未观看",
            _ => "Unwatched",
        };
        if self.in_progress() {
            let seconds = self.media.position_ms / 1000;
            format!("{status} · {}:{:02}", seconds / 60, seconds % 60)
        } else if self.visible() && !self.summary.is_empty() {
            format!("{status} · {}", clipped(&self.summary, 180))
        } else {
            status.into()
        }
    }
    pub fn edit(&mut self, title: &str, summary: &str, manual: bool) -> Result<(), String> {
        if self.manual && !manual {
            return Err("manual edit protected".into());
        }
        if title.trim().is_empty()
            || title.len() > 384
            || summary.len() > 1800
            || title.chars().chain(summary.chars()).any(char::is_control)
        {
            return Err("invalid title or summary".into());
        }
        self.title = title.trim().to_owned();
        self.summary = summary.trim().to_owned();
        self.manual = manual;
        Ok(())
    }
}

impl Library {
    pub fn save(&self) -> Result<String, String> {
        let data = serde_json::to_string(self).map_err(|e| e.to_string())?;
        if data.len() > 512 * 1024 {
            return Err("library storage limit reached".into());
        }
        Ok(data)
    }

    pub fn merge(&mut self, folder: &str, offset: u32, list: MediaList) -> Result<(), String> {
        let size = list.items.len() as u32;
        if size > 256
            || offset.saturating_add(size) > list.total
            || (size == 0 && offset < list.total)
        {
            return Err("invalid scan page".into());
        }
        let mut known: BTreeMap<_, _> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, e)| (e.media.id.clone(), i))
            .collect();
        for mut media in list.items {
            if media.id.is_empty()
                || media.id.len() > 96
                || !media.id.split('.').all(|s| {
                    s.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
                        && s.bytes()
                            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                })
            {
                return Err("invalid media handle".into());
            }
            media.name = clipped(&media.name, 512);
            if file_title(&media.name).trim().is_empty() {
                return Err("empty media title".into());
            }
            if let Some(i) = known.get(&media.id) {
                self.items[*i].media = media;
            } else {
                known.insert(media.id.clone(), self.items.len());
                self.items.push(Entry::new(media));
            }
        }
        self.scan = Some(Progress {
            folder_key: folder_key(folder),
            next: offset + size,
            total: list.total,
        });
        Ok(())
    }

    pub fn matching(&self, query: &str, season: Option<u32>, resume: bool) -> Vec<usize> {
        let needle = query.trim().to_lowercase();
        self.items
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                (!resume || e.in_progress())
                    && (season.is_none() || e.season() == season)
                    && (needle.is_empty()
                        || e.public_title().to_lowercase().contains(&needle)
                        || e.visible() && e.summary.to_lowercase().contains(&needle))
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// Each metadata edit is its own durable checkpoint. A disconnected
    /// assistant can resume by listing the same page and skipping done entries.
    pub fn tool(&mut self, request: &ToolRequest) -> Result<(Value, Option<String>), String> {
        let data = &request.input;
        match request.tool.as_str() {
            "search" => {
                let offset = data["offset"].as_u64().ok_or("invalid offset")? as usize;
                let season = data
                    .get("season")
                    .map(|v| {
                        v.as_u64()
                            .and_then(|n| u32::try_from(n).ok())
                            .ok_or("invalid season")
                    })
                    .transpose()?;
                let matches =
                    self.matching(data["query"].as_str().unwrap_or_default(), season, false);
                let items:Vec<_>=matches.iter().skip(offset).take(20).map(|&i|{
                    let entry=&self.items[i];
                    json!({"id":entry.media.id,"title":entry.public_title(),"manual":entry.manual,"summarized":!entry.summary.is_empty()})
                }).collect();
                Ok((json!({"items":items,"total":matches.len()}), None))
            }
            "annotate" => {
                let item = self
                    .items
                    .iter_mut()
                    .find(|e| e.media.id == data["id"])
                    .ok_or("unknown library item")?;
                item.edit(
                    data["title"].as_str().ok_or("missing title")?,
                    data["summary"].as_str().ok_or("missing summary")?,
                    false,
                )?;
                Ok((json!({"updated":true}), Some(self.save()?)))
            }
            _ => Err("unknown library tool".into()),
        }
    }
}
