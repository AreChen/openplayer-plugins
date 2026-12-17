//! Import-free SDK 3 guest. The native host owns authorization, file access,
//! image resolution, playback, and persistence of this plugin's preference.
mod library;

use library::{Library, clipped, folder_key};
use openplayer_plugin_sdk::{
    Component, MediaList, NativePage, PageItem, PageLayout, PlaybackContext, ToolResult,
    ViewCommand, ViewEvent, ViewRequest, ViewResponse, export_plugin, export_view,
};
use serde::{Deserialize, Serialize};

const WINDOW: usize = 12;

fn invoke(index: u32, _: PlaybackContext) -> Option<u32> {
    (index == 0).then_some(index)
}
export_plugin!(invoke);
export_view!(render);

#[derive(Default, Deserialize, Serialize)]
struct State {
    folder: String,
    pending: Option<u32>,
    selection: Option<usize>,
    query: String,
    season: Option<u32>,
    resume: bool,
    list: bool,
    offset: usize,
    reveal: bool,
}

impl State {
    fn list(&mut self, offset: u32, limit: u16) -> ViewCommand {
        self.pending = Some(offset);
        ViewCommand::ListMedia {
            folder: self.folder.clone(),
            offset,
            limit,
        }
    }
    fn progress<'a>(&self, lib: &'a Library) -> Option<&'a library::Progress> {
        lib.scan
            .as_ref()
            .filter(|s| s.folder_key == folder_key(&self.folder))
    }

    fn apply(
        &mut self,
        req: &ViewRequest,
        lib: &mut Library,
        out: &mut ViewResponse,
    ) -> Result<(), String> {
        let field = |id: &str| req.fields.get(id).map(String::as_str).unwrap_or_default();
        match &req.event {
            ViewEvent::BrowserOpen { folder: true, path } => {
                *self = Self {
                    folder: path.clone(),
                    ..Self::default()
                };
            }
            ViewEvent::Click { id } => match id.as_str() {
                "preview" if !self.folder.is_empty() => out.command = Some(self.list(0, 1)),
                "continue" if !self.folder.is_empty() => {
                    if let Some(scan) = self.progress(lib)
                        && scan.next < scan.total
                    {
                        out.command = Some(self.list(scan.next, 64));
                    }
                }
                "refresh" if !self.folder.is_empty() => out.command = Some(self.list(0, 64)),
                "search" => {
                    self.query = clipped(field("query"), 128);
                    let season = field("season").trim();
                    self.season = if season.is_empty() {
                        None
                    } else {
                        Some(season.parse().map_err(|_| "invalid season")?)
                    };
                    self.offset = 0;
                }
                "resume" => {
                    self.resume = !self.resume;
                    self.offset = 0;
                }
                "layout" => self.list = !self.list,
                "next" => self.offset = self.offset.saturating_add(WINDOW),
                "prev" => self.offset = self.offset.saturating_sub(WINDOW),
                "back" => {
                    self.selection = None;
                    self.reveal = false;
                }
                "show" => self.reveal = true,
                "save" | "play" | "course" | "watched" => {
                    let item = self
                        .selection
                        .and_then(|i| lib.items.get_mut(i))
                        .ok_or("no item")?;
                    match id.as_str() {
                        "play" => {
                            out.command = Some(ViewCommand::PlayMedia {
                                id: item.media.id.clone(),
                            });
                            return Ok(());
                        }
                        "course" => item.course = !item.course,
                        "watched" => item.watched = !item.watched,
                        _ => item.edit(field("title"), field("summary"), true)?,
                    }
                    out.save = Some(lib.save()?);
                }
                _ => {
                    if let Some(i) = id
                        .strip_prefix("item-")
                        .and_then(|v| v.parse().ok())
                        .filter(|i| *i < lib.items.len())
                    {
                        self.selection = Some(i);
                        self.reveal = false;
                    }
                }
            },
            ViewEvent::Completed { text } => {
                if let Some(offset) = self.pending.take() {
                    let list: MediaList = serde_json::from_str(text).map_err(|e| e.to_string())?;
                    let first = list.items.first().map(|item| item.id.clone());
                    lib.merge(&self.folder, offset, list)?;
                    out.save = Some(lib.save()?);
                    if offset == 0
                        && let Some(id) = first
                    {
                        self.selection = lib.items.iter().position(|e| e.media.id == id);
                        self.reveal = false;
                    }
                }
            }
            ViewEvent::Cancelled | ViewEvent::Failed => {
                self.pending = None;
                return Err("scan or playback stopped".into());
            }
            _ => (),
        }
        Ok(())
    }

    fn page(&mut self, lib: &Library, zh: bool, out: &mut ViewResponse) {
        let t = |en, cn| if zh { cn } else { en };
        if let Some(item) = self.selection.and_then(|i| lib.items.get(i)) {
            out.button("back", t("Back to library", "返回媒体库"), false);
            out.label(item.public_title());
            out.label(item.detail(zh));
            out.button(
                "play",
                if item.in_progress() {
                    t("Continue watching", "继续观看")
                } else {
                    t("Play", "播放")
                },
                true,
            );
            if item.visible() || self.reveal {
                out.input("title", t("Title", "标题"), &item.title);
                out.input(
                    "summary",
                    t("Summary or notes", "摘要或笔记"),
                    &item.summary,
                );
                out.button("save", t("Save and protect edits", "保存并保护修改"), true);
                if item.manual {
                    out.label(t("Manual edits protected", "已保护手工修改"));
                }
            } else {
                out.button("show", t("Reveal title and notes", "显示标题和笔记"), false);
            }
            out.button(
                "course",
                if item.course {
                    t("Treat as a show", "设为剧集")
                } else {
                    t("Treat as a course", "设为课程")
                },
                false,
            );
            out.button(
                "watched",
                if item.watched {
                    t("Clear watched mark", "取消看完标记")
                } else {
                    t("Mark watched", "标记为已看完")
                },
                false,
            );
            return;
        }
        if !self.folder.is_empty() {
            if let Some(scan) = self.progress(lib) {
                out.label(format!(
                    "{} {}/{}",
                    t("Scanned", "已扫描"),
                    scan.next,
                    scan.total
                ));
                if scan.next < scan.total {
                    out.button("continue", t("Scan next batch", "扫描下一批"), true);
                }
                out.button("refresh", t("Refresh from beginning", "从头刷新"), false);
            } else {
                out.button("preview", t("Preview one episode", "预览一集"), true);
            }
        } else {
            out.label(t(
                "Open Media Library on a folder in the browser to scan or resume.",
                "在资源浏览器的文件夹菜单中打开媒体库，开始或继续扫描。",
            ));
        }
        if lib.items.is_empty() {
            return;
        }
        out.input("query", t("Title or notes", "标题或笔记"), &self.query);
        out.input(
            "season",
            t("Season number", "季号"),
            self.season.map(|n| n.to_string()).unwrap_or_default(),
        );
        out.button("search", t("Search", "搜索"), true);
        out.button(
            "resume",
            if self.resume {
                t("All videos", "所有视频")
            } else {
                t("Continue watching", "继续观看")
            },
            false,
        );
        out.button(
            "layout",
            if self.list {
                t("Poster grid", "海报墙")
            } else {
                t("List", "列表")
            },
            false,
        );
        let matches = lib.matching(&self.query, self.season, self.resume);
        self.offset = self
            .offset
            .min(matches.len().saturating_sub(1) / WINDOW * WINDOW);
        let items = matches
            .iter()
            .skip(self.offset)
            .take(WINDOW)
            .map(|&idx| {
                let entry = &lib.items[idx];
                PageItem {
                    id: format!("item-{idx}"),
                    title: entry.public_title(),
                    detail: entry.detail(zh),
                    image: (!self.list).then(|| entry.media.id.clone()),
                    page: None,
                }
            })
            .collect();
        out.components.push(Component::Page {
            page: NativePage {
                page: "library".into(),
                title: format!("{} · {}", t("Library", "媒体库"), matches.len()),
                layout: if self.list {
                    PageLayout::List {}
                } else {
                    PageLayout::Grid { columns: 3 }
                },
                offset: self.offset as u32,
                total: matches.len() as u32,
                items,
            },
        });
        if self.offset > 0 {
            out.button("prev", t("Previous", "上一页"), false);
        }
        if self.offset + WINDOW < matches.len() {
            out.button("next", t("Next", "下一页"), false);
        }
    }
}

fn load(req: &ViewRequest) -> Result<Library, String> {
    match req.preference.as_deref() {
        None | Some("") => Ok(Library::default()),
        Some(data) => serde_json::from_str(data).map_err(|_| "cannot load library".into()),
    }
}

fn run_tool(
    req: &ViewRequest,
    request: &openplayer_plugin_sdk::ToolRequest,
    out: &mut ViewResponse,
) -> Result<ToolResult, String> {
    let mut lib = load(req)?;
    let input = &request.input;
    match request.tool.as_str() {
        "scan" => {
            let folder = input["folder"]
                .as_str()
                .filter(|f| !f.is_empty() && !f.contains('\0'))
                .ok_or("invalid folder")?;
            let offset = input["offset"]
                .as_u64()
                .and_then(|v| u32::try_from(v).ok())
                .ok_or("invalid offset")?;
            let limit = input["limit"]
                .as_u64()
                .filter(|v| (1..=256).contains(v))
                .ok_or("invalid limit")? as u16;
            let mut state = State {
                folder: folder.into(),
                ..Default::default()
            };
            out.command = Some(state.list(offset, limit));
            out.state = serde_json::to_string(&state).map_err(|e| e.to_string())?;
            Ok(ToolResult::Accepted)
        }
        "play" => {
            let item = lib
                .items
                .iter()
                .find(|e| e.media.id == input["id"])
                .ok_or("unknown library item")?;
            out.command = Some(ViewCommand::PlayMedia {
                id: item.media.id.clone(),
            });
            Ok(ToolResult::Accepted)
        }
        _ => {
            let (output, save) = lib.tool(request)?;
            out.save = save;
            Ok(ToolResult::Succeeded { output })
        }
    }
}

fn render(req: ViewRequest) -> ViewResponse {
    let mut out = ViewResponse::default();
    if let ViewEvent::Tool { request } = &req.event {
        out.result = Some(
            run_tool(&req, request, &mut out)
                .unwrap_or_else(|message| ToolResult::Failed { message }),
        );
        return out;
    }
    let Ok(mut lib) = load(&req) else {
        out.label(if req.chinese {
            "媒体库无法读取，已保留原始数据。"
        } else {
            "Cannot read library. Stored data was preserved."
        });
        return out;
    };
    let mut state: State = serde_json::from_str(&req.state).unwrap_or_default();
    if let Err(error) = state.apply(&req, &mut lib, &mut out) {
        lib = load(&req).unwrap_or_default();
        out.label(if req.chinese {
            match error.as_str() {
                "invalid season" => "请输入数字季号。",
                "invalid title or summary" => "请输入标题，标题限 384 字节，摘要限 1800 字节。",
                "library storage limit reached" => "媒体库存储已满，保留了之前的进度。",
                _ => "操作未完成，已保留上次保存的数据。",
            }
            .into()
        } else {
            clipped(&error, 512)
        });
    }
    state.page(&lib, req.chinese, &mut out);
    out.state = serde_json::to_string(&state).unwrap_or_default();
    out
}

#[cfg(test)]
mod tests;
