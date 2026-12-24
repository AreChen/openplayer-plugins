//! Import-free catalog guest. The native host executes typed requests and returns
//! one bounded display page. No media URL or connection secret belongs here.
mod library;
#[cfg(test)]
mod tests;
mod tools;

use openplayer_plugin_sdk::{
    CatalogAction as Action, CatalogItem as Item, CatalogPage as Page, CatalogQuery as Query,
    CatalogRequest, Component, PageItem, PageLayout, PlaybackContext, PosterDensity, Section,
    ToolResult, ViewCommand, ViewEvent, ViewRequest, ViewResponse, export_plugin, export_view,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn invoke(index: u32, _: PlaybackContext) -> Option<u32> {
    (index == 0).then_some(0)
}
export_plugin!(invoke);
export_view!(render);

#[derive(Default, Serialize, Deserialize)]
struct State {
    query: Query,
    parents: Vec<Query>,
    pane: String,
    selected: String,
    protocol: String,
    address: String,
    selection: String,

    lookup: Vec<(String, String)>,
    options: BTreeMap<String, String>,
    flags: [bool; 3],
    recursive: bool,
    pending: bool,
}

impl State {
    fn text(&self, key: &str) -> &str {
        self.options.get(key).map_or("", String::as_str)
    }
    fn query(section: Section) -> Query {
        Query {
            section,
            limit: 36,
            ..Default::default()
        }
    }
    fn switch(&mut self, section: Section) {
        self.query = Self::query(section);
        self.parents.clear();
        self.pane.clear();
        self.selected.clear();
    }
    fn enter(&mut self, query: Query) {
        if self.parents.len() == 24 {
            self.parents.remove(0);
        }
        self.parents.push(std::mem::replace(&mut self.query, query));
        self.pane.clear();
    }
    fn back(&mut self) {
        if !self.pane.is_empty() {
            self.pane.clear();
            return;
        }
        self.query = self
            .parents
            .pop()
            .unwrap_or_else(|| Self::query(Section::Home));
    }
    fn option(&self, key: &str, value: &str) -> Action {
        Action::Configure {
            target: String::new(),
            key: key.into(),
            value: value.into(),
        }
    }
    fn click(
        &mut self,
        id: &str,
        fields: &BTreeMap<String, String>,
    ) -> Result<Action, &'static str> {
        let s = |name: &str| fields.get(name).cloned().unwrap_or_default();
        let number = |name: &str| {
            if s(name).trim().is_empty() {
                Ok(None)
            } else {
                s(name)
                    .trim()
                    .parse::<u32>()
                    .map(Some)
                    .map_err(|_| "number")
            }
        };
        let item = || self.query.item.clone();
        let selected = || self.selected.clone();
        let arg = || id.split_once('.').map_or("", |(_, s)| s).to_owned();
        Ok(match id {
            "home" | "browse" | "sources" | "collections" | "settings" | "resume" | "favorites"
            | "unmatched" | "maintenance" | "tasks" => {
                self.switch(match id {
                    "home" => Section::Home,
                    "browse" => Section::Browse,
                    "collections" => Section::Collections,
                    "settings" => Section::Settings,
                    "resume" => Section::Continue,
                    "favorites" => Section::Favorites,
                    "maintenance" => Section::Maintenance,
                    "unmatched" => Section::Unmatched,
                    "tasks" => Section::Tasks,
                    _ => Section::Sources,
                });
                Action::Read
            }
            "back" => {
                self.back();
                Action::Read
            }
            "prev" | "next" => {
                let q = &mut self.query;
                q.offset = if id == "next" {
                    q.offset.saturating_add(q.limit.into())
                } else {
                    q.offset.saturating_sub(q.limit.into())
                };
                Action::Read
            }
            "search" => {
                if self.query.section == Section::Home {
                    self.enter(Self::query(Section::Browse));
                }
                self.query.offset = 0;
                self.query.text = s("query").trim().to_owned();
                Action::Read
            }
            "clear" => {
                self.query.offset = 0;
                self.query.text.clear();
                Action::Read
            }
            "layout" | "default-layout" => self.option(
                "layout",
                match self.text("layout") {
                    "list" => "landscape",
                    "landscape" => "posters",
                    _ => "list",
                },
            ),
            "density" => self.option(
                "density",
                match self.text("density") {
                    "compact" => "comfortable",
                    "comfortable" => "standard",
                    _ => "compact",
                },
            ),
            "spoilers" => self.option(
                "spoilers",
                if self.text("spoilers") == "show" {
                    "hide"
                } else {
                    "show"
                },
            ),
            "autoplay" => self.option(
                "autoplay",
                if self.text("autoplay") == "off" {
                    "on"
                } else {
                    "off"
                },
            ),
            "auto-refresh" => self.option(
                "refresh",
                if self.text("refresh") == "on" {
                    "off"
                } else {
                    "on"
                },
            ),
            "auto-match" => self.option(
                "scrape",
                if self.text("scrape") == "on" {
                    "off"
                } else {
                    "on"
                },
            ),
            "start" => self.option(
                "start",
                match self.text("start") {
                    "library" => "browser",
                    "browser" => "last",
                    "last" => "player",
                    _ => "library",
                },
            ),
            "cache" => self.option(
                "cache",
                match self.text("cache") {
                    "1" => "2",
                    "4" => "8",
                    "8" => "1",
                    _ => "4",
                },
            ),
            "play-all" | "shuffle" => Action::PlayGroup {
                shuffle: id == "shuffle",
            },
            "new-collection" => Action::Collection {
                name: s("collection"),
                items: vec![],
                remove: false,
            },
            "organize" | "confirm-delete" | "sections" => {
                self.pane = id.into();
                Action::Read
            }
            "save-order" | "delete" => {
                self.pane.clear();
                Action::Organize {
                    name: s("collection"),
                    from: number("from")?.unwrap_or(0),
                    to: number("to")?.unwrap_or(0),
                    delete: id == "delete",
                }
            }
            "save-home" => {
                let mut layout = vec![];
                for key in ["continue", "recent", "shows", "favorites", "collections"] {
                    let order = number(if key == "collections" {
                        "collections-order"
                    } else {
                        key
                    })?
                    .unwrap_or(0);
                    if order > 0 {
                        layout.push((order, key));
                    }
                }
                layout.sort_by_key(|v| v.0);
                let value = layout.iter().map(|v| v.1).collect::<Vec<_>>().join(",");
                self.pane.clear();
                self.option("home", if value.is_empty() { "none" } else { &value })
            }
            "auto-skip" => self.option(
                "skip",
                if self.text("skip") == "off" {
                    "on"
                } else {
                    "off"
                },
            ),
            "sort" => {
                self.query.order = match self.query.order.as_str() {
                    "name" => "year",
                    "year" => "rating",
                    "rating" => "flat",
                    "flat" => "",
                    _ => "name",
                }
                .into();
                self.query.offset = 0;
                Action::Read
            }
            "local" => {
                self.switch(Section::Sources);
                self.selection.clear();
                self.recursive = true;
                self.pane = "local".into();
                Action::Read
            }
            "preview" | "pick" => {
                let path = std::mem::take(&mut self.selection);
                let label = s("name");
                self.switch(Section::Browse);
                Action::Scan {
                    folder: path,
                    label,
                    category: s("category"),
                    recursive: self.recursive,
                }
            }
            "recursive" => {
                self.recursive = !self.recursive;
                Action::Read
            }
            "save-skip" => {
                let a = number("intro")?.unwrap_or(0);
                let b = number("end")?.unwrap_or(0);
                if b > 0 && b <= a {
                    return Err("number");
                }
                self.pane.clear();
                Action::Configure {
                    target: item(),
                    key: "markers".into(),
                    value: format!("{a},{b}"),
                }
            }
            "share" | "unshare" => Action::Configure {
                target: selected(),
                key: id.into(),
                value: s("consumer"),
            },
            _ if id.starts_with("pause.")
                || id.starts_with("cancel.")
                || id.starts_with("resumejob.") =>
            {
                Action::Task {
                    id: arg(),
                    command: id.split('.').next().unwrap().trim_end_matches("job").into(),
                }
            }
            "refresh" => Action::Refresh { id: selected() },
            "test" => Action::Test { source: selected() },
            "relocate" => Action::Relocate { source: selected() },
            "confirm-source" => {
                self.pane = "confirm-source".into();
                Action::Read
            }
            "remove-source" => {
                let id = selected();
                self.switch(Section::Sources);
                Action::RemoveSource { id }
            }
            "save-source" => Action::Configure {
                target: selected(),
                key: "label".into(),
                value: s("name"),
            },
            "source-category" => Action::Configure {
                target: selected(),
                key: "category".into(),
                value: s("category"),
            },
            "discover" => {
                self.pane = "discovery".into();
                Action::Discover
            }
            "connect" => Action::Connect {
                protocol: self.protocol.clone(),
                endpoint: s("address"),
                username: s("username"),
                label: s("name"),
            },
            "import" => Action::ImportRemote {
                source: self.query.source.clone(),
                parent: self.query.group.clone(),
                label: s("name"),
                category: s("category"),
            },
            "play" | "restart" => Action::Play {
                id: item(),
                restart: id == "restart",
            },
            "inspect" => Action::Inspect { id: item() },
            "reveal" => {
                self.query.reveal = true;
                Action::Read
            }
            "favorite" | "unfavorite" => Action::Favorite {
                id: item(),
                value: id == "favorite",
            },
            "watch" | "unwatch" | "watch-season" | "unwatch-season" => Action::Watched {
                id: item(),
                value: id.starts_with("watch"),
                season: id.ends_with("-season"),
            },
            "locate" => Action::Locate { id: item() },
            "edit" | "notes" | "correct" | "confirm-remove" | "backup" | "tmdb" | "manage"
            | "about" | "skip" => {
                self.pane = id.into();
                Action::Read
            }
            "save" => {
                let action = Action::Edit {
                    id: item(),
                    title: s("title"),
                    summary: s("summary"),
                    series: s("series"),
                    season: number("season")?,
                    episode: number("episode")?,
                };
                self.pane.clear();
                action
            }
            "add-to" | "remove-from" => {
                let action = Action::Collection {
                    name: s("collection"),
                    items: vec![item()],
                    remove: id == "remove-from",
                };
                self.pane.clear();
                action
            }
            "remove" => {
                let id = item();
                self.switch(Section::Browse);
                Action::Remove { id }
            }
            "picture" | "background" => Action::Picture {
                id: item(),
                backdrop: id == "background",
            },
            "set-tmdb" => Action::SetTmdb {
                language: s("language"),
            },
            "candidates" => {
                self.pane = "results".into();
                Action::Candidates {
                    id: item(),
                    text: s("title"),
                }
            }
            "match-id" | "series-id" => {
                let tmdb = s("tmdb-id").trim().parse().map_err(|_| "number")?;
                self.pane.clear();
                Action::Match {
                    id: item(),
                    tmdb,
                    series: id == "series-id",
                }
            }
            "match" => Action::AutoMatch {
                source: self.query.source.clone(),
            },
            "clear-cache" => Action::ClearCache,
            "export" => Action::Export {
                history: self.flags[0],
                artwork: self.flags[1],
                servers: self.flags[2],
            },
            "restore" => Action::Restore,
            "backups-history" | "backups-art" | "backups-host" => {
                let i = match id {
                    "backups-history" => 0,
                    "backups-art" => 1,
                    _ => 2,
                };
                self.flags[i] = !self.flags[i];
                Action::Read
            }
            _ if id.starts_with("open.") => {
                let key = arg();
                let mut q = match key.chars().next() {
                    Some('g') => Self::query(Section::Episodes),
                    Some('a' | 'c' | 'd') => Self::query(Section::Collections),
                    _ => Self::query(Section::Detail),
                };
                if q.section == Section::Detail {
                    q.item = key
                } else {
                    q.group = key;
                }
                self.enter(q);
                Action::Read
            }
            _ if id.starts_with("season.") => {
                self.query.season = arg().trim_start_matches("s").parse().ok();
                self.query.offset = 0;
                Action::Read
            }
            _ if id.starts_with("show.") => {
                let mut q = Self::query(Section::Episodes);
                q.group = arg();
                self.enter(q);
                Action::Read
            }
            _ if id.starts_with("play.") => Action::Play {
                id: arg(),
                restart: false,
            },
            _ if id.starts_with("protocol.") => {
                self.switch(Section::Sources);
                self.protocol = arg();
                self.address.clear();
                self.pane = "connect".into();
                Action::Read
            }
            _ if id.starts_with("discovered.") => {
                self.address = self
                    .lookup
                    .iter()
                    .find(|v| v.0 == arg())
                    .ok_or("selection")?
                    .1
                    .clone();
                self.protocol = "jellyfin".into();
                self.pane = "connect".into();
                Action::Read
            }
            _ if id.starts_with("source.") => {
                self.selected = arg();
                self.pane = "source".into();
                Action::Read
            }
            _ if id.starts_with("toggle.") => {
                let (key, value) = id[7..].split_once('.').ok_or("selection")?;
                Action::Configure {
                    target: selected(),
                    key: key.into(),
                    value: value.into(),
                }
            }
            _ if id.starts_with("filter.") => {
                let mut q = Self::query(Section::Browse);
                q.source = arg();
                self.enter(q);
                Action::Read
            }
            _ if id.starts_with("remote.") => {
                let mut q = Self::query(Section::Remote);
                q.source = arg();
                self.enter(q);
                Action::Read
            }
            _ if id.starts_with("folder.") => {
                let mut q = self.query.clone();
                q.group = arg();
                q.offset = 0;
                self.enter(q);
                Action::Read
            }
            _ if id.starts_with("choose.") => {
                let raw = arg();
                let (mode, num) = raw.split_once('.').ok_or("selection")?;
                let tmdb = num.trim_start_matches('t').parse().map_err(|_| "number")?;
                self.pane.clear();
                Action::Match {
                    id: item(),
                    tmdb,
                    series: mode == "series",
                }
            }
            _ => return Err("selection"),
        })
    }
}

fn render(req: ViewRequest) -> ViewResponse {
    let mut out = ViewResponse::default();
    if let ViewEvent::Tool { request } = &req.event {
        match tools::request(request) {
            Ok(request) => {
                out.command = Some(ViewCommand::Catalog {
                    request: Box::new(request),
                });
                out.result = Some(ToolResult::Accepted);
            }
            Err(message) => out.result = Some(ToolResult::Failed { message }),
        }
        return out;
    }
    let mut state: State = serde_json::from_str(&req.state).unwrap_or_else(|_| State {
        query: State::query(Section::Home),
        recursive: true,
        ..Default::default()
    });
    // A rejected form is a field-only reply. The host keeps the remaining
    // values and the current record, including credentials that never enter Wasm.
    if let ViewEvent::Click { id } = &req.event {
        let fields = match id.as_str() {
            "save" => &["season", "episode"][..],
            "save-skip" => &["intro", "end"],
            "match-id" | "series-id" => &["tmdb-id"],
            _ => &[],
        };
        let mut reject = |field: &str, cn: &str, en: &str| {
            out.components.push(Component::FieldError {
                field: field.into(),
                message: if req.chinese { cn } else { en }.to_owned(),
            })
        };
        for field in fields {
            if let Some(value) = req.fields.get(*field)
                && (*field == "tmdb-id" || !value.trim().is_empty())
                && value.trim().parse::<u32>().is_err()
            {
                reject(
                    field,
                    "请输入有效的非负整数。",
                    "Enter a non-negative whole number.",
                );
            }
        }
        let number = |key: &str| {
            req.fields
                .get(key)
                .and_then(|s| s.trim().parse::<u32>().ok())
                .unwrap_or(0)
        };
        if id == "save-skip" && number("end") > 0 && number("end") <= number("intro") {
            reject(
                "end",
                "片尾开始时间应晚于片头结束时间。",
                "Credits must start after the intro ends.",
            );
        }
        if id == "save" && req.fields.get("summary").is_some_and(|v| v.len() > 1800) {
            reject(
                "summary",
                "简介最多 1800 字节。",
                "Keep the overview within 1800 bytes.",
            );
        }
        if id == "search"
            && req
                .fields
                .get("query")
                .is_some_and(|v| v.trim().len() > 512)
        {
            reject(
                "query",
                "搜索内容最多 512 字节。",
                "Keep the search within 512 bytes.",
            );
        }
        if !out.components.is_empty() {
            return out;
        }
    }
    let action = match &req.event {
        ViewEvent::BrowserOpen { path, folder: true } => {
            state.switch(Section::Sources);
            state.selection = path.clone();
            state.pane = "local".into();
            Some(Action::Read)
        }
        ViewEvent::Open | ViewEvent::Playback { .. } => Some(Action::Read),
        ViewEvent::Click { id } => match state.click(id, &req.fields) {
            Ok(action) => Some(action),
            Err(_) => {
                out.label(if req.chinese {
                    "请检查输入的编号和选项。"
                } else {
                    "Check the selected item and numbers."
                });
                out.button("back", if req.chinese { "返回" } else { "Back" }, false);
                None
            }
        },
        ViewEvent::Completed { text } if state.pending => {
            state.pending = false;
            if let Ok(page) = serde_json::from_str::<Page>(text) {
                state.render_page(page, req.chinese, &mut out);
            } else {
                out.label(if req.chinese {
                    "无法读取媒体库。"
                } else {
                    "Unable to read the library."
                });
            }
            None
        }
        _ => None,
    };
    if let Some(action) = action {
        state.pending = true;
        out.command = Some(ViewCommand::Catalog {
            request: Box::new(CatalogRequest {
                action,
                query: state.query.clone(),
            }),
        });
    }
    out.state = serde_json::to_string(&state).unwrap_or_default();
    out
}
