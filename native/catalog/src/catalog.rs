use openplayer_plugin_sdk::{
    API_VERSION, Action, HostAction, LocalizedText, Permission, PluginManifest, Runtime,
};
use serde::Serialize;

// The published SDK pinned by this workspace predates playback controls.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Package {
    #[serde(flatten)]
    manifest: PluginManifest,
    #[serde(skip_serializing_if = "Option::is_none")]
    playback_control: Option<PlaybackControl>,
}

#[derive(Serialize)]
struct PlaybackControl {
    icon: &'static str,
    actions: Vec<String>,
}

impl Package {
    fn with_playback_control(mut self, icon: &'static str) -> Self {
        self.playback_control = Some(PlaybackControl {
            icon,
            actions: self
                .manifest
                .actions
                .iter()
                .map(|action| action.id.clone())
                .collect(),
        });
        self
    }

    pub fn to_json(&self) -> Result<String, String> {
        self.manifest.validate()?;
        serde_json::to_string_pretty(self).map_err(|error| error.to_string())
    }
}

fn action(id: &str, en: &str, zh: &str, command: HostAction) -> Action {
    Action {
        id: id.into(),
        label: LocalizedText::new(en, zh),
        command,
    }
}

fn package(id: &str, name: LocalizedText, permission: Permission, actions: Vec<Action>) -> Package {
    Package {
        manifest: PluginManifest {
            api_version: API_VERSION,
            id: id.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            name,
            permissions: vec![permission],
            actions,
            runtime: None,
        },
        playback_control: None,
    }
}

pub fn packages() -> [(&'static str, Package); 3] {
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
    )
    .with_playback_control("camera");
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
    )
    .with_playback_control("subtitles");
    subtitles.manifest.runtime = Some(Runtime::Wasm);
    [
        ("network-stream", stream),
        ("capture-tools", capture),
        ("subtitle-typography", subtitles),
    ]
}
