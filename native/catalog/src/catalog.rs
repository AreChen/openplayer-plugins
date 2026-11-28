use openplayer_plugin_sdk::{
    API_VERSION, Action, HostAction, LocalizedText, Permission, PluginManifest, Runtime,
};

fn action(id: &str, en: &str, zh: &str, command: HostAction) -> Action {
    Action {
        id: id.into(),
        label: LocalizedText::new(en, zh),
        command,
    }
}

fn package(
    id: &str,
    name: LocalizedText,
    permission: Permission,
    actions: Vec<Action>,
) -> PluginManifest {
    PluginManifest {
        api_version: API_VERSION,
        id: id.into(),
        version: env!("CARGO_PKG_VERSION").into(),
        name,
        permissions: vec![permission],
        actions,
        runtime: None,
    }
}

pub fn packages() -> [(&'static str, PluginManifest); 3] {
    let stream = package(
        "dev.openplayer.network.stream",
        LocalizedText::new("Network Stream", "网络流"),
        Permission::OpenStream,
        vec![action(
            "open-stream",
            "Open network stream…",
            "打开网络流…",
            HostAction::OpenStreamDialog,
        )],
    );
    let capture = package(
        "dev.openplayer.capture.tools",
        LocalizedText::new("Capture Tools", "截图工具"),
        Permission::Capture,
        vec![action(
            "save-screenshot",
            "Save screenshot",
            "保存截图",
            HostAction::CaptureScreenshot,
        )],
    );
    let mut subtitles = package(
        "dev.openplayer.subtitle.typography",
        LocalizedText::new("Subtitle Typography", "字幕排版"),
        Permission::SubtitleStyle,
        vec![
            action(
                "smaller",
                "Decrease subtitle size",
                "缩小字幕",
                HostAction::SetSubtitleScale { scale: 0.8 },
            ),
            action(
                "reset",
                "Reset subtitle size",
                "还原字幕大小",
                HostAction::SetSubtitleScale { scale: 1.0 },
            ),
            action(
                "larger",
                "Increase subtitle size",
                "放大字幕",
                HostAction::SetSubtitleScale { scale: 1.25 },
            ),
        ],
    );
    subtitles.runtime = Some(Runtime::Wasm);
    [
        ("network-stream", stream),
        ("capture-tools", capture),
        ("subtitle-typography", subtitles),
    ]
}
