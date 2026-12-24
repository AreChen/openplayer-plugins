//! Views have no access to local paths. Only display choices are persisted.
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
    let t = |en, zh| if req.chinese { zh } else { en };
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
                        error = Some(t(
                            "Check the addresses and the 16-view limit.",
                            "请检查地址格式，总路数不能超过 16。",
                        ));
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
                        error = Some(t(
                            "Use seconds or a time such as 01:30.",
                            "请输入秒数或时间，例如 01:30。",
                        ));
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
        ("watch", t("Sources", "播放源"), "frames"),
        ("layout", t("Layout", "布局"), "category"),
        ("controls", t("Controls", "控制"), "settings"),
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
            out.button("files", t("Open files", "本地视频"), true);
            out.button("network", t("Add URL", "网络流"), s.network);
            if s.network {
                #[cfg(feature = "host35")]
                out.components.push(Component::TextArea {
                    id: "sources".into(),
                    label: t(
                        "Stream URLs · one per line or separated by spaces",
                        "网络地址 · 换行或空格分隔",
                    )
                    .into(),
                    value: s.urls.clone(),
                });
                #[cfg(not(feature = "host35"))]
                out.input(
                    "sources",
                    t(
                        "Stream URLs · separate with spaces",
                        "网络地址 · 多个地址用空格分隔",
                    ),
                    &s.urls,
                );
                out.label("HTTP(S)  ·  HLS  ·  RTSP  ·  RTMP");
                let label = t("Connect", "连接播放");
                #[cfg(feature = "host35")]
                out.components.push(Component::ActionBar {
                    items: vec![openplayer_plugin_sdk::ViewAction {
                        id: "add".into(),
                        label: label.into(),
                        primary: true,
                        disabled_reason: (s.sessions.len() >= 16).then(|| {
                            t(
                                "Close a view to add a source.",
                                "已达 16 路上限，请先关闭一个画面。",
                            )
                            .into()
                        }),
                    }],
                });
                #[cfg(not(feature = "host35"))]
                out.button("add", label, true);
            }
            if s.sessions.is_empty() {
                out.components.push(control(
                    "start",
                    t("Get started", "开始观看"),
                    Widget::Group,
                ));
                out.label(t(
                    "Drop videos here or open multiple files. Add up to 16 views.",
                    "拖入视频或一次选择多个文件，最多同时观看 16 路。",
                ));
            } else {
                out.components.push(control(
                    "count",
                    &format!("{}    {} / 16", t("Views", "当前画面"), s.sessions.len()),
                    Widget::Group,
                ));
                for item in &s.sessions {
                    let detail = match item.state {
                        VideoState::Failed => t("Failed", "失败"),
                        VideoState::Ended => t("Ended", "已结束"),
                        VideoState::Paused => t("Paused", "已暂停"),
                        VideoState::Reconnecting => t("Retrying", "重连中"),
                        VideoState::Connecting => t("Opening", "连接中"),
                        _ if item.audible => t("Listening", "收听中"),
                        _ => t("Playing", "播放中"),
                    };
                    out.components.push(Component::SessionRow {
                        id: format!("listen-{}", item.id),
                        session: item.id,
                        detail: detail.into(),
                    });
                }
                out.label(t(
                    "Click to listen. Double-click to zoom. Drag to move the window, or hold Shift and drag to swap views.",
                    "单击收听，双击放大。拖动画面移动窗口，按住 Shift 拖动可交换位置。",
                ));
            }
        }
        1 => {
            out.components.push(control(
                "columns",
                t("Columns", "每行画面数"),
                Widget::SegmentedControl {
                    index: s.layout.columns as usize,
                    options: [t("Auto", "自动"), "1", "2", "3", "4"]
                        .map(str::to_owned)
                        .to_vec(),
                },
            ));
            out.label(t(
                "Auto adapts to your window and the number of views.",
                "自动布局会根据窗口大小和播放路数调整。",
            ));
            out.components.push(control(
                "gapless",
                t("Remove gaps", "无间距排列"),
                Widget::Switch {
                    checked: s.layout.gapless,
                },
            ));
            out.components.push(control(
                "stats",
                t("Playback statistics", "显示性能统计"),
                Widget::Switch {
                    checked: s.layout.statistics,
                },
            ));
            out.label(t(
                "See decoder, output rate and dropped frames on each video.",
                "查看各路解码方式、实际提交帧率和丢帧数。",
            ));
            out.button("reset", t("Reset layout", "恢复默认布局"), false);
        }
        _ => {
            if !s.sessions.is_empty() {
                out.components
                    .push(control("group", t("All views", "全部画面"), Widget::Group));
                out.button("play", t("Play", "播放"), false);
                out.button("pause", t("Pause", "暂停"), false);
                out.button("silent", t("Mute", "静音"), false);
                out.components.push(control(
                    "sync",
                    t("Local videos", "本地视频"),
                    Widget::Group,
                ));
                out.input(
                    "seconds",
                    t("Position · seconds or hh:mm:ss", "定位到 · 秒数或 00:00:00"),
                    &s.seconds,
                );
                out.button("seek", t("Seek together", "同步跳转"), true);
            }
            out.components.push(control(
                "shortcuts",
                t("Shortcuts", "快捷键"),
                Widget::Group,
            ));
            out.components.push(Component::TextBlock {
                id: "keys".into(),
                text: t(
                    "← / →    Seek −5 / +5 seconds\n↑ / ↓    Adjust volume\nCtrl + arrows    Select a view\nSpace    Play / pause selection\nShift + Space    Play / pause all\nMiddle-click / F11    Full screen\nShift + drag    Swap views\nEsc    Restore view",
                    "← / →　后退 / 前进 5 秒\n↑ / ↓　调节音量\nCtrl + 方向键　切换收听\n空格　播放 / 暂停选中画面\nShift + 空格　播放 / 暂停全部\n鼠标中键 / F11　切换全屏\nShift + 拖动　交换画面\nEsc　还原画面",
                ).into(),
            });
            if !s.sessions.is_empty() {
                if s.confirm {
                    out.label(t(
                        "Close all views and remove all sources?",
                        "关闭全部画面并清空播放源？",
                    ));
                    out.button("cancel", t("Cancel", "取消"), false);
                    out.button("stop", t("Close all", "确认关闭"), true);
                } else {
                    out.button("close-all", t("Close all views", "关闭全部画面"), false);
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
