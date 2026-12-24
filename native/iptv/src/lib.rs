//! Native IPTV sidebar. List parsing, filtering, paging and source selection live here.
use openplayer_plugin_sdk::{
    Component, PlaybackContext, ViewCommand, ViewEvent, ViewRequest, ViewResponse, export_plugin,
    export_view,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

fn invoke(index: u32, _: PlaybackContext) -> Option<u32> {
    (index == 0).then_some(index)
}
export_plugin!(invoke);
export_view!(render);

#[derive(Default, Serialize, Deserialize)]
struct Preferences {
    url: String,
    group: String,
    channel: String,
    station_group: String,
    source: usize,
}

#[derive(Default, Serialize, Deserialize)]
struct State {
    list: String,
    page: usize,
    selected: Preferences,
}

struct Station<'a> {
    group: &'a str,
    name: &'a str,
    urls: Vec<&'a str>,
}

fn stations(list: &str) -> Vec<Station<'_>> {
    let mut channels = Vec::<Station>::new();
    let mut indexes = BTreeMap::new();
    let mut group = "";
    let mut title = "";
    for line in list.lines().map(str::trim) {
        if let Some(record) = line.strip_prefix("#EXTINF:") {
            group = record
                .split_once("group-title=\"")
                .and_then(|(_, s)| s.split_once('"'))
                .map_or("", |(g, _)| g);
            title = record.rsplit_once(',').map_or("", |(_, s)| s.trim());
        } else if let Some(g) = line.strip_prefix("#EXTGRP:") {
            group = g.trim();
        } else if !line.starts_with('#') && !line.is_empty() {
            let name = if title.is_empty() {
                line.split('?').next().unwrap_or(line)
            } else {
                title
            };
            if (line.starts_with("https://") || line.starts_with("http://"))
                && line.len() <= 4096
                && name.len() <= 240
                && group.len() <= 160
                && !line
                    .chars()
                    .chain(name.chars())
                    .chain(group.chars())
                    .any(char::is_control)
            {
                let index = *indexes.entry((group, name)).or_insert_with(|| {
                    channels.push(Station {
                        group,
                        name,
                        urls: Vec::new(),
                    });
                    channels.len() - 1
                });
                let urls = &mut channels[index].urls;
                if urls.len() < 32 && !urls.contains(&line) {
                    urls.push(line);
                }
            }
            group = "";
            title = "";
        }
    }
    channels
}

const PAGE: usize = 24;

fn render(req: ViewRequest) -> ViewResponse {
    let mut state = serde_json::from_str::<State>(&req.state).unwrap_or_else(|_| State {
        selected: req
            .preference
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default(),
        ..Default::default()
    });
    let mut ui = ViewResponse::default();
    let tr = |en, cn| if req.chinese { cn } else { en };
    let click = match &req.event {
        ViewEvent::Click { id } => id.as_str(),
        _ => "",
    };
    let prefs = &mut state.selected;
    let url = req
        .fields
        .get("url")
        .unwrap_or(&prefs.url)
        .trim()
        .to_owned();
    let query = if click == "clear" {
        ""
    } else {
        req.fields.get("query").map_or("", String::as_str)
    };
    if let ViewEvent::Completed { text } = &req.event {
        state.list = text
            .trim_start_matches('\u{feff}')
            .lines()
            .map(str::trim)
            .filter(|s| {
                s.starts_with("#EXTINF:")
                    || s.starts_with("#EXTGRP:")
                    || s.starts_with("http://")
                    || s.starts_with("https://")
            })
            .collect::<Vec<_>>()
            .join("\n");
        state.page = 0;
    }
    ui.input(
        "url",
        tr("M3U address · HTTP(S)", "M3U 地址 · HTTP(S)"),
        &url,
    );
    ui.button("load", tr("Load list", "加载频道"), true);
    if click == "load" {
        if url.starts_with("https://") || url.starts_with("http://") {
            if prefs.url != url {
                state.list.clear();
                *prefs = Preferences {
                    url,
                    ..Default::default()
                };
            }
            ui.command = Some(ViewCommand::FetchText {
                field: "url".into(),
            });
        } else {
            let message = tr(
                "Enter an HTTP or HTTPS address.",
                "请输入 HTTP 或 HTTPS 地址。",
            );
            #[cfg(feature = "host35")]
            ui.components.push(Component::FieldError {
                field: "url".into(),
                message: message.into(),
            });
            #[cfg(not(feature = "host35"))]
            ui.label(message);
        }
    }
    if matches!(req.event, ViewEvent::Cancelled) {
        ui.label(tr("Loading cancelled", "已取消加载"));
    }
    let channels = stations(&state.list);
    if channels.is_empty() {
        ui.label(tr(
            "Load an M3U list with HTTP(S) streams. The address is saved locally.",
            "加载包含 HTTP(S) 频道的 M3U 列表。地址会保存在本机。",
        ));
    } else {
        let label = tr("Channel or group", "频道或分组");
        #[cfg(feature = "host35")]
        ui.components.push(Component::Search {
            id: "query".into(),
            label: label.into(),
            value: query.into(),
            submit: "search".into(),
            clear: Some("clear".into()),
        });
        #[cfg(not(feature = "host35"))]
        {
            ui.input("query", label, query);
            ui.button("search", tr("Search", "搜索"), false);
        }
        let groups: Vec<_> = channels
            .iter()
            .map(|c| c.group)
            .filter(|g| !g.is_empty())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if click == "group" || !groups.contains(&prefs.group.as_str()) {
            prefs.group = if click == "group" {
                groups
                    .get(
                        groups
                            .iter()
                            .position(|g| *g == prefs.group)
                            .map_or(0, |i| i + 1),
                    )
                    .copied()
                    .unwrap_or("")
                    .to_owned()
            } else {
                String::new()
            };
        }
        if click == "all" {
            prefs.group.clear();
        }
        if !groups.is_empty() {
            ui.button(
                "group",
                format!(
                    "{}  ›",
                    if prefs.group.is_empty() {
                        tr("All groups", "所有分组")
                    } else {
                        &prefs.group
                    }
                ),
                !prefs.group.is_empty(),
            );
            if !prefs.group.is_empty() {
                ui.button("all", tr("All", "全部"), false);
            }
        }
        if let Some(i) = click
            .strip_prefix("station-")
            .and_then(|n| n.parse::<usize>().ok())
            && let Some(channel) = channels.get(i)
        {
            prefs.source = if prefs.channel == channel.name && prefs.station_group == channel.group
            {
                (prefs.source + 1) % channel.urls.len()
            } else {
                0
            };
            prefs.channel = channel.name.to_owned();
            prefs.station_group = channel.group.to_owned();
            ui.command = Some(ViewCommand::PlayStream {
                url: channel.urls[prefs.source].to_owned(),
            });
        }
        let needle = query.trim().to_lowercase();
        let visible = channels
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                (prefs.group.is_empty() || prefs.group == c.group)
                    && (needle.is_empty()
                        || c.name.to_lowercase().contains(&needle)
                        || c.group.to_lowercase().contains(&needle))
            })
            .collect::<Vec<_>>();
        if visible.is_empty() {
            ui.label(tr(
                "No matching channels. Check the group or search text.",
                "没有匹配的频道，请检查分组或搜索内容。",
            ));
        }
        let last = visible.len().saturating_sub(1) / PAGE;
        state.page = match click {
            "prev" => state.page.saturating_sub(1),
            "next" => state.page + 1,
            "search" | "group" | "all" | "clear" => 0,
            _ => state.page,
        }
        .min(last);
        ui.label(format!(
            "{} {}  ·  {} / {}",
            visible.len(),
            tr("channels", "个频道"),
            state.page + 1,
            last + 1
        ));
        if state.page > 0 {
            ui.button("prev", tr("Previous", "上一页"), false);
        }
        if state.page < last {
            ui.button("next", tr("Next", "下一页"), false);
        }
        for (i, c) in visible.into_iter().skip(state.page * PAGE).take(PAGE) {
            let current = c.name == prefs.channel && c.group == prefs.station_group;
            let detail = if c.urls.len() > 1 {
                format!(
                    "{} {}/{}",
                    tr("Source", "切源"),
                    if current {
                        prefs.source % c.urls.len() + 1
                    } else {
                        1
                    },
                    c.urls.len()
                )
            } else {
                c.group.into()
            };
            ui.components.push(Component::Row {
                id: format!("station-{i}"),
                label: format!("{}{}", if current { "▶  " } else { "" }, c.name),
                detail,
            });
        }
    }
    if matches!(click, "load" | "all" | "group") || click.starts_with("station-") {
        ui.save = serde_json::to_string(prefs).ok();
    }
    if let Ok(data) = serde_json::to_string(&state)
        && data.len() <= 512 * 1024
    {
        ui.state = data;
    } else {
        ui.components.truncate(2);
        ui.label(tr(
            "List too large. Try a smaller list.",
            "列表过大，请换用更小的列表。",
        ));
    }
    ui
}

#[test]
fn filters_sources_and_finds_a_station() {
    let mut req=ViewRequest{event:ViewEvent::Completed{text:"#EXTM3U\n#EXTINF:-1 group-title=\"News\",A\nhttps://test/a\n#EXTINF:-1 group-title=\"News\",A\nhttps://test/b\nfile:///x\n#EXTINF:-1,Radio\nhttps://test/r".into()},..Default::default()};
    let output = render(req.clone());
    assert_eq!(
        output
            .components
            .iter()
            .filter(|c| matches!(c, Component::Row { .. }))
            .count(),
        2
    );
    req.state = output.state;
    req.fields.insert("query".into(), "NEWS".into());
    req.event = ViewEvent::Click {
        id: "station-0".into(),
    };
    let output = render(req.clone());
    assert_eq!(
        output
            .components
            .iter()
            .filter(|c| matches!(c, Component::Row { .. }))
            .count(),
        1
    );
    assert!(matches!(output.command,Some(ViewCommand::PlayStream{url}) if url=="https://test/a"));
    req.state = output.state;
    let output = render(req);
    assert!(matches!(output.command,Some(ViewCommand::PlayStream{url}) if url=="https://test/b"));
}
