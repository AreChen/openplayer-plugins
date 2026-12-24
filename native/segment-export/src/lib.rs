use openplayer_plugin_sdk::{
    PlaybackContext, RecordingFormat, ViewCommand, ViewEvent, ViewRequest, ViewResponse,
    export_plugin, export_view,
};

fn invoke(index: u32, _: PlaybackContext) -> Option<u32> {
    (index == 0).then_some(index)
}
export_plugin!(invoke);
export_view!(render);

fn stamp(ms: u64) -> String {
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        ms / 3600000,
        ms / 60000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

#[cfg(feature = "host35")]
use openplayer_plugin_sdk::parse_timecode as parse;

#[cfg(not(feature = "host35"))]
fn parse(value: &str) -> Option<u64> {
    let mut parts = value.trim().rsplit(':');
    let seconds = parts.next()?.parse::<f64>().ok()?;
    let minutes = parts.next().map(str::parse::<u64>).transpose().ok()?;
    let hours = parts.next().map(str::parse::<u64>).transpose().ok()?;
    if parts.next().is_some()
        || !(0.0..1e9).contains(&seconds)
        || (minutes.is_some() && seconds >= 60.)
        || (hours.is_some() && minutes? >= 60)
    {
        return None;
    }
    hours
        .unwrap_or(0)
        .checked_mul(3600000)?
        .checked_add(minutes.unwrap_or(0).checked_mul(60000)?)?
        .checked_add((seconds * 1000.).round() as u64)
}

fn render(req: ViewRequest) -> ViewResponse {
    let mut ui = ViewResponse::default();
    let zh = req.chinese;
    let tr = |en, cn| if zh { cn } else { en };
    let Some(player) = req.playback.filter(|p| p.loaded && p.duration_ms > 0) else {
        ui.label(tr(
            "Open a video to mark a range.",
            "请先打开视频，再选取片段。",
        ));
        return ui;
    };
    let click = match &req.event {
        ViewEvent::Click { id } => id.as_str(),
        _ => "",
    };
    let reset = matches!(
        req.event,
        ViewEvent::Playback {
            event: openplayer_plugin_sdk::PlaybackEvent::Loaded
        }
    );
    let value = |field: &str, initial: u64| {
        if reset {
            stamp(initial)
        } else {
            req.fields
                .get(field)
                .cloned()
                .unwrap_or_else(|| stamp(initial))
        }
    };
    let whole = click == "whole";
    let mut start = if whole {
        stamp(0)
    } else {
        value(
            "start",
            player
                .position_ms
                .min(player.duration_ms.saturating_sub(100)),
        )
    };
    let mut end = if whole {
        stamp(player.duration_ms)
    } else {
        value(
            "end",
            player
                .position_ms
                .saturating_add(10000)
                .min(player.duration_ms),
        )
    };
    if click == "mark-start" {
        let here = player
            .position_ms
            .min(player.duration_ms.saturating_sub(100));
        start = stamp(here);
        if parse(&end).is_none_or(|ms| ms > player.duration_ms || ms.saturating_sub(here) < 100) {
            end = stamp(here.saturating_add(10_000).min(player.duration_ms));
        }
    } else if click == "mark-end" {
        let here = player.position_ms.max(100).min(player.duration_ms);
        end = stamp(here);
        if parse(&start).is_none_or(|ms| here.saturating_sub(ms) < 100) {
            start = stamp(here.saturating_sub(10_000));
        }
    }
    let mkv = match click {
        "mp4" | "mkv" => {
            ui.save = Some(click.into());
            click == "mkv"
        }
        _ => {
            if req.state.is_empty() {
                req.preference.as_deref() == Some("mkv")
            } else {
                req.state == "mkv"
            }
        }
    };
    ui.state = if mkv { "mkv" } else { "mp4" }.into();

    ui.input(
        "start",
        tr("Start · hh:mm:ss.mmm", "起点 · 时:分:秒.毫秒"),
        &start,
    );
    ui.input(
        "end",
        tr("End · hh:mm:ss.mmm", "终点 · 时:分:秒.毫秒"),
        &end,
    );
    #[cfg(feature = "host35")]
    ui.components
        .push(openplayer_plugin_sdk::Component::TimeRange {
            start: "start".into(),
            end: "end".into(),
            submit: "export".into(),
            duration_ms: player.duration_ms,
            minimum_ms: 100,
        });
    ui.button("mark-start", tr("Mark in", "标记起点"), false);
    ui.button("mark-end", tr("Mark out", "标记终点"), false);
    ui.button("whole", tr("Whole", "整片"), false);
    if !req.fields.contains_key("videoExport") {
        ui.label(tr("Container · H.264", "封装格式 · H.264"));
        ui.button("mp4", "MP4", !mkv);
        ui.button("mkv", "MKV", mkv);
    }
    #[cfg(feature = "host35")]
    let bounds =
        openplayer_plugin_sdk::validate_time_range(&start, &end, player.duration_ms, 100).ok();
    #[cfg(not(feature = "host35"))]
    let bounds = parse(&start)
        .zip(parse(&end))
        .filter(|(a, b)| b.saturating_sub(*a) >= 100 && *b <= player.duration_ms);
    if let Some((start_ms, end_ms)) = bounds {
        #[cfg(not(feature = "host35"))]
        ui.label(format!(
            "{}  {}",
            tr("Duration", "时长"),
            stamp(end_ms - start_ms)
        ));

        if click == "export" {
            ui.command = Some(ViewCommand::Export {
                start_ms,
                end_ms,
                format: if mkv {
                    RecordingFormat::Mkv
                } else {
                    RecordingFormat::Mp4
                },
            });
        }
    } else {
        #[cfg(not(feature = "host35"))]
        ui.label(tr(
            "Choose at least 0.1 s within this video.",
            "请选取视频范围内至少 0.1 秒的片段。",
        ));
    }
    let submit = tr("Add to queue", "加入队列");
    #[cfg(not(feature = "host35"))]
    ui.button("export", submit, true);
    #[cfg(feature = "host35")]
    ui.components
        .push(openplayer_plugin_sdk::Component::ActionBar {
            items: vec![openplayer_plugin_sdk::ViewAction {
                id: "export".into(),
                label: submit.into(),
                primary: true,
                disabled_reason: None,
            }],
        });
    match req.event {
        ViewEvent::Completed { .. } => ui.label(tr("Export saved", "导出已保存")),
        ViewEvent::Cancelled => ui.label(tr("Export cancelled", "导出已取消")),
        _ => {}
    }
    ui
}

#[test]
fn mark_and_export() {
    assert_eq!(parse("1:03.500"), Some(63500));
    assert_eq!(parse("12.501"), Some(12501));
    for invalid in [
        "NaN",
        "-2",
        "1:70",
        "2:61:10",
        "",
        "999999999999999999:10:10",
    ] {
        assert!(parse(invalid).is_none());
    }
    let mut req = ViewRequest {
        event: ViewEvent::Click {
            id: "export".into(),
        },
        playback: Some(PlaybackContext {
            loaded: true,
            duration_ms: 20000,
            ..Default::default()
        }),
        ..Default::default()
    };
    req.fields.insert("start".into(), "8.25".into());
    req.fields.insert("end".into(), "3".into());
    let output = render(req.clone());
    assert!(output.command.is_none());
    #[cfg(feature = "host35")]
    assert!(output.components.iter().any(
        |c| matches!(c,openplayer_plugin_sdk::Component::TimeRange{submit,..} if submit=="export")
    ));
    #[cfg(not(feature = "host35"))]
    assert!(output.components.iter().any(|c| matches!(c,
        openplayer_plugin_sdk::Component::Button { id, .. } if id == "export"
    )));
    output.validate(&req, &[]).unwrap();
    req.fields.insert("end".into(), "9".into());
    assert!(matches!(
        render(req).command,
        Some(ViewCommand::Export {
            start_ms: 8250,
            end_ms: 9000,
            ..
        })
    ));
}

#[test]
fn export_seek_keeps_marks_and_new_media_resets_them() {
    use openplayer_plugin_sdk::{Component, PlaybackEvent};
    let mut request = ViewRequest {
        event: ViewEvent::Playback {
            event: PlaybackEvent::Seek,
        },
        playback: Some(PlaybackContext {
            loaded: true,
            duration_ms: 12000,
            position_ms: 12000,
            ..Default::default()
        }),
        ..Default::default()
    };
    request.fields.insert("start".into(), "3.5".into());
    request.fields.insert("end".into(), "7".into());
    let bounds = |req| {
        render(req)
            .components
            .into_iter()
            .filter_map(|item| match item {
                Component::Input { value, .. } => Some(value),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(bounds(request.clone()), ["3.5", "7"]);
    request.event = ViewEvent::Click {
        id: "mark-start".into(),
    };
    assert_eq!(bounds(request.clone()), ["00:00:11.900", "00:00:12.000"]);
    request.event = ViewEvent::Click {
        id: "mark-end".into(),
    };
    request.playback.as_mut().unwrap().position_ms = 1500;
    assert_eq!(bounds(request.clone()), ["00:00:00.000", "00:00:01.500"]);
    request.playback.as_mut().unwrap().position_ms = 12000;
    request.event = ViewEvent::Playback {
        event: PlaybackEvent::Loaded,
    };
    assert_eq!(bounds(request), ["00:00:11.900", "00:00:12.000"]);
}
