//! Views have no access to local paths. Only display choices are persisted.
mod text;

use openplayer_plugin_sdk::{
    Component, Control, PlaybackContext, SessionCommand as Cmd, VideoSession, VideoState,
    ViewCommand, ViewEvent, ViewRequest, ViewResponse, Widget, export_plugin, export_view,
};
use serde::{Deserialize, Serialize};
fn invoke(index: u32, _: PlaybackContext) -> Option<u32> {
    (index == 0).then_some(index)
}
export_plugin!(invoke);
export_view!(render);

#[derive(Default, Deserialize, Serialize)]
struct Options {
    columns: u8,
    gapless: bool,
    statistics: bool,
}
#[derive(Default, Deserialize, Serialize)]
struct State {
    layout: Options,
    tab: usize,
    network: bool,
    confirm: bool,
    sessions: Vec<VideoSession>,
    urls: String,
    seconds: String,
}
fn position(text: &str) -> Option<u64> {
    let fields: Vec<_> = text.trim().split(':').collect();
    if fields.len() > 3 {
        return None;
    }
    let mut seconds = 0.;
    for (i, field) in fields.iter().enumerate() {
        if field.is_empty()
            || !field
                .chars()
                .all(|c| c.is_ascii_digit() || (c == '.' && i + 1 == fields.len()))
        {
            return None;
        }
        let part = field.parse::<f64>().ok()?;
        if i > 0 && part >= 60. {
            return None;
        }
        seconds = 60. * seconds + part;
    }
    (seconds < 360000.).then_some((seconds * 1000.).round() as u64)
}
fn render(req: ViewRequest) -> ViewResponse {
    #[cfg(feature = "host35")]
    let lang = req.language_index();
    #[cfg(not(feature = "host35"))]
    let lang = usize::from(req.chinese);
    let mut out = ViewResponse::default();
    let mut s: State = serde_json::from_str(&req.state).unwrap_or_default();
    let mut command = None;
    let mut configure = false;
    let mut error = None;
    if let Some(value) = req.fields.get("sources") {
        s.urls = value.clone();
    }
    if let Some(value) = req.fields.get("seconds") {
        s.seconds = value.clone();
    }
    match req.event {
        ViewEvent::Open => {
            if let Some(saved) = req.preference {
                s.layout = serde_json::from_str(&saved).unwrap_or_else(|_| Options {
                    columns: saved.parse().unwrap_or(0),
                    ..Default::default()
                });
                s.layout.columns = s.layout.columns.min(4);
            }
            configure = true;
        }
        ViewEvent::Sessions { sessions } => s.sessions = sessions,
        ViewEvent::Click { id } => {
            let confirmed = s.confirm;
            s.confirm = false;
            match id.as_str() {
                "watch" => s.tab = 0,
                "layout" => s.tab = 1,
                "controls" => s.tab = 2,
                "files" => command = Some(Cmd::PickFiles),
                "network" => s.network = !s.network,
                "add" => {
                    let urls = s
                        .urls
                        .split_whitespace()
                        .map(str::to_string)
                        .collect::<Vec<_>>();
                    let enough = s.sessions.len() + urls.len() <= 16;
                    let add = Cmd::Add { urls };
                    if enough && add.validate().is_ok() {
                        command = Some(add);
                        s.urls.clear();
                        s.network = false;
                    } else {
                        error = Some(text::BAD_ADDRESS[lang]);
                    }
                }
                "columns" | "stats" | "gapless" | "reset" => {
                    let value = req.fields.get(&id).map(String::as_str);
                    match id.as_str() {
                        "columns" => {
                            s.layout.columns =
                                value.and_then(|v| v.parse::<u8>().ok()).unwrap_or(0).min(4)
                        }
                        "stats" => s.layout.statistics = value == Some("true"),
                        "gapless" => s.layout.gapless = value == Some("true"),
                        _ => s.layout = Options::default(),
                    }
                    out.save = serde_json::to_string(&s.layout).ok();
                    configure = true;
                }
                "play" | "pause" => {
                    command = Some(Cmd::Pause {
                        id: None,
                        paused: id == "pause",
                    })
                }
                "silent" => command = Some(Cmd::Focus { id: None }),
                "close-all" => s.confirm = true,
                "stop" if confirmed => {
                    command = Some(Cmd::Close { id: None });
                    s.sessions.clear();
                    s.tab = 0;
                }
                "seek" => {
                    if let Some(milliseconds) = position(&s.seconds) {
                        command = Some(Cmd::Seek {
                            id: None,
                            milliseconds,
                        });
                    } else {
                        error = Some(text::BAD_TIME[lang]);
                    }
                }
                _ => {
                    if let Some(id) = id.strip_prefix("listen-").and_then(|v| v.parse().ok()) {
                        command = Some(Cmd::Focus { id: Some(id) });
                    }
                }
            }
        }
        _ => {}
    }
    if configure {
        command = Some(Cmd::Configure {
            columns: s.layout.columns,
            gapless: s.layout.gapless,
            statistics: s.layout.statistics,
            subscribe: true,
        });
    }
    let tabs = [
        ("watch", text::SOURCES[lang], "frames"),
        ("layout", text::LAYOUT[lang], "category"),
        ("controls", text::CONTROLS[lang], "settings"),
    ];
    #[cfg(feature = "host35")]
    out.components.push(Component::IconTabs {
        items: tabs
            .into_iter()
            .map(|(id, label, icon)| openplayer_plugin_sdk::ViewTab {
                id: id.into(),
                label: label.into(),
                icon: icon.into(),
            })
            .collect(),
        active: s.tab,
    });
    #[cfg(not(feature = "host35"))]
    out.components.push(Component::Tabs {
        items: tabs
            .into_iter()
            .map(|(id, label, _)| (id.into(), label.into()))
            .collect(),
        active: s.tab,
    });
    let control = |id: &str, label: &str, widget| {
        Component::Control(Control {
            id: id.into(),
            label: label.into(),
            tooltip: String::new(),
            widget,
        })
    };
    if let Some(e) = error {
        #[cfg(feature = "host35")]
        if (s.tab == 0 && s.network) || (s.tab == 2 && !s.sessions.is_empty()) {
            out.components.push(Component::FieldError {
                field: if s.tab == 0 { "sources" } else { "seconds" }.into(),
                message: e.into(),
            });
        } else {
            out.label(e);
        }
        #[cfg(not(feature = "host35"))]
        out.label(e);
    }
    match s.tab {
        0 => {
            out.button("files", text::FILES[lang], true);
            out.button("network", text::ADD_URL[lang], s.network);
            if s.network {
                #[cfg(feature = "host35")]
                out.components.push(Component::TextArea {
                    id: "sources".into(),
                    label: text::URLS[lang].into(),
                    value: s.urls.clone(),
                });
                #[cfg(not(feature = "host35"))]
                out.input("sources", text::URLS_LEGACY[lang], &s.urls);
                out.label("HTTP(S)  ·  HLS  ·  RTSP  ·  RTMP");
                let label = text::CONNECT[lang];
                #[cfg(feature = "host35")]
                out.components.push(Component::ActionBar {
                    items: vec![openplayer_plugin_sdk::ViewAction {
                        id: "add".into(),
                        label: label.into(),
                        primary: true,
                        disabled_reason: (s.sessions.len() >= 16).then(|| text::LIMIT[lang].into()),
                    }],
                });
                #[cfg(not(feature = "host35"))]
                out.button("add", label, true);
            }
            if s.sessions.is_empty() {
                out.components
                    .push(control("start", text::GET_STARTED[lang], Widget::Group));
                out.label(text::INTRO[lang]);
            } else {
                out.components.push(control(
                    "count",
                    &format!("{}    {} / 16", text::VIEWS[lang], s.sessions.len()),
                    Widget::Group,
                ));
                for item in &s.sessions {
                    let detail = match item.state {
                        VideoState::Failed => text::FAILED[lang],
                        VideoState::Ended => text::ENDED[lang],
                        VideoState::Paused => text::PAUSED[lang],
                        VideoState::Reconnecting => text::RETRYING[lang],
                        VideoState::Connecting => text::OPENING[lang],
                        _ if item.audible => text::LISTENING[lang],
                        _ => text::PLAYING[lang],
                    };
                    out.components.push(Component::SessionRow {
                        id: format!("listen-{}", item.id),
                        session: item.id,
                        detail: detail.into(),
                    });
                }
                out.label(text::GESTURES[lang]);
            }
        }
        1 => {
            out.components.push(control(
                "columns",
                text::COLUMNS[lang],
                Widget::SegmentedControl {
                    index: s.layout.columns as usize,
                    options: [text::AUTO[lang], "1", "2", "3", "4"]
                        .map(str::to_owned)
                        .to_vec(),
                },
            ));
            out.label(text::AUTO_HINT[lang]);
            out.components.push(control(
                "gapless",
                text::GAPLESS[lang],
                Widget::Switch {
                    checked: s.layout.gapless,
                },
            ));
            out.components.push(control(
                "stats",
                text::STATISTICS[lang],
                Widget::Switch {
                    checked: s.layout.statistics,
                },
            ));
            out.label(text::STATS_HINT[lang]);
            out.button("reset", text::RESET[lang], false);
        }
        _ => {
            if !s.sessions.is_empty() {
                out.components
                    .push(control("group", text::ALL_VIEWS[lang], Widget::Group));
                out.button("play", text::PLAY[lang], false);
                out.button("pause", text::PAUSE[lang], false);
                out.button("silent", text::MUTE[lang], false);
                out.components
                    .push(control("sync", text::LOCAL_VIDEOS[lang], Widget::Group));
                out.input("seconds", text::POSITION[lang], &s.seconds);
                out.button("seek", text::SEEK[lang], true);
            }
            out.components
                .push(control("shortcuts", text::SHORTCUTS[lang], Widget::Group));
            out.components.push(Component::TextBlock {
                id: "keys".into(),
                text: text::KEYS[lang].into(),
            });
            if !s.sessions.is_empty() {
                if s.confirm {
                    out.label(text::CONFIRM_CLOSE[lang]);
                    out.button("cancel", text::CANCEL[lang], false);
                    out.button("stop", text::CLOSE_ALL[lang], true);
                } else {
                    out.button("close-all", text::CLOSE_VIEWS[lang], false);
                }
            }
        }
    }
    out.state = serde_json::to_string(&s).unwrap();
    out.command = command.map(|command| ViewCommand::Sessions { command });
    out
}
#[test]
fn batches_sources_without_saving_urls() {
    let mut request = ViewRequest {
        event: ViewEvent::Click { id: "add".into() },
        ..Default::default()
    };
    request.fields.insert(
        "sources".into(),
        "rtsp://server/live https://host/test.m3u8".into(),
    );
    let r = render(request);
    assert!(
        matches!(r.command,Some(ViewCommand::Sessions{command:Cmd::Add{urls}}) if urls.len()==2)
    );
    assert!(r.save.is_none() && !r.state.contains("server"));
}
#[test]
fn rejects_non_streams() {
    let mut request = ViewRequest {
        event: ViewEvent::Click { id: "add".into() },
        ..Default::default()
    };
    request
        .fields
        .insert("sources".into(), "file:///private".into());
    assert!(render(request).command.is_none());
}

#[test]
fn sync_time_and_layout_migration() {
    assert_eq!(position("1:02:03.5"), Some(3723500));
    for bad in ["-1", "60:60", "abc", "1:", "inf", "1.1:00"] {
        assert_eq!(position(bad), None);
    }
    let r = render(ViewRequest {
        preference: Some("2".into()),
        ..Default::default()
    });
    assert!(matches!(
        r.command,
        Some(ViewCommand::Sessions {
            command: Cmd::Configure { columns: 2, .. }
        })
    ));
}
#[test]
fn close_requires_confirmation() {
    let click = |id: &str, state| {
        render(ViewRequest {
            event: ViewEvent::Click { id: id.into() },
            state,
            ..Default::default()
        })
    };
    assert!(click("stop", String::new()).command.is_none());
    let r = click("close-all", String::new());
    assert!(matches!(
        click("stop", r.state).command,
        Some(ViewCommand::Sessions {
            command: Cmd::Close { id: None }
        })
    ));
}
