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
            "Open a local video to mark a range.",
            "请先打开本地视频，再选取片段。",
        ));
        return ui;
    };
    let click = match &req.event {
        ViewEvent::Click { id } => id.as_str(),
        _ => "",
    };
    let reset = matches!(req.event, ViewEvent::Playback { .. });
    let value = |field: &str, initial: u64| {
        if reset {
            stamp(initial)
        } else if Some(field) == click.strip_prefix("mark-") {
            stamp(player.position_ms.min(player.duration_ms))
        } else {
            req.fields
                .get(field)
                .cloned()
                .unwrap_or_else(|| stamp(initial))
        }
    };
    let start = value("start", player.position_ms);
    let end = value(
        "end",
        player
            .position_ms
            .saturating_add(10000)
            .min(player.duration_ms),
    );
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
    ui.button("mark-start", tr("Mark in here", "标记当前为起点"), false);
    ui.input(
        "end",
        tr("End · hh:mm:ss.mmm", "终点 · 时:分:秒.毫秒"),
        &end,
    );
    ui.button("mark-end", tr("Mark out here", "标记当前为终点"), false);
    ui.label(tr("Container · H.264", "封装格式 · H.264"));
    ui.button("mp4", "MP4", !mkv);
    ui.button("mkv", "MKV", mkv);
    if let (Some(start_ms), Some(end_ms)) = (parse(&start), parse(&end))
        && start_ms < end_ms
        && end_ms <= player.duration_ms
        && end_ms - start_ms >= 100
    {
        ui.label(format!(
            "{}  {}",
            tr("Duration", "时长"),
            stamp(end_ms - start_ms)
        ));
        ui.button("export", tr("Export clip", "导出片段"), true);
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
        ui.label(tr(
            "Choose at least 0.1 s within this video.",
            "请选取视频范围内至少 0.1 秒的片段。",
        ));
    }
    match req.event {
        ViewEvent::Completed { .. } => ui.label(tr("Clip saved", "片段已保存")),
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
