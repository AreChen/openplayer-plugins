# Native OpenPlayer plugins

These packages target OpenPlayer builds with the current plugin API 2 host panel actions. The Rust catalog emits one bilingual manifest per plugin. Subtitle Typography runs portable Rust code compiled to WebAssembly for its quick scale commands.

## Official catalog

| Plugin | Available through API 2 | Remaining 1.x features |
| --- | --- | --- |
| [Network Stream](../plugins/network-stream) | Opens the native URL dialog, with HLS loading and stream history handled by the player. | Legacy playlist and context menu placements. |
| [Capture Tools](catalog/src/capture-tools.opplugin.json) | The camera button opens a panel for PNG, JPEG and WebP screenshots and MKV, MP4 and TS recording. The output defaults to the system Downloads folder. | Legacy context menu placement. |
| [Subtitle Typography](catalog/src/subtitle-typography.opplugin.json) | **Tracks & Subtitles** gains font, size, scale, letter spacing, position, color, outline, shadow and ASS style override. The Rust guest still steps between 80%, 100% and 125% for the quick scale commands. | |
| [XeFG](catalog/src/xefg.opplugin.json) | Opens the host's CUDA XeMFG settings on Windows x64. The host offers 2×, 4× and 6× with the supported runtime. | See the legacy package below. |
| [DLSS NR](catalog/src/dlssnr.opplugin.json) | Opens the host's DLSS NR settings on Windows x64. | See the legacy package below. |
| [IPTV Channel Switcher](../plugins/iptv-channel-switcher) | Pending | Fetching channel lists, caching, search and source switching. |
| [Multi-Stream Wall](../plugins/multi-stream-wall) | Pending | Multi-tile mpv playback, WebRTC/WHEP, per-source controls and telemetry. |
| [Segment Export](../plugins/segment-export) | Pending | Time range selection, audio/video export jobs, filename and destination controls. |

Capture Tools, Subtitle Typography, XeFG and DLSS NR use the SDK's shared `openPanel` action. The camera button starts visible. The effects buttons start visible on Windows x64. Subtitle Typography contributes an action to the native track panel and offers an optional shortcut. **Settings → Playback bar** manages these buttons alongside the player's controls. [Native panels and placement](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md#native-panel-contributions)

The DLSSNR and XeFG repositories contain the separate experimental packages for the 1.x Windows host. The Rust SDK guide covers the 2.x settings actions and runtime requirements. [DLSSNR](https://github.com/AreChen/openplayer-dlssnr) · [XeFG](https://github.com/AreChen/openplayer-xefg) · [Rust SDK guide](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md)

## Build and verify

Run these commands from this directory. Rustup reads the pinned compiler and WebAssembly target from `rust-toolchain.toml`.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked -p subtitle-typography --release --target wasm32-unknown-unknown
cargo run --locked -p openplayer-official-plugins -- target/packages target/wasm32-unknown-unknown/release/subtitle_typography.wasm
```

For a desktop build, copy the generated files to `apps/desktop/native/assets/plugins/`. The host includes XeFG and DLSS NR on Windows x64. Independent plugins belong in the player's plugins directory and use their own plugin IDs. A repeated bundled ID produces a duplicate-package diagnostic.

```text
network-stream.opplugin.json
capture-tools.opplugin.json
subtitle-typography.opplugin.json
subtitle-typography.wasm
xefg.opplugin.json
dlssnr.opplugin.json
```

To verify a player's embedded files, pass its asset directory to the same generator with `--check`. This checks the serialized manifests and compiled guest byte for byte.

```sh
cargo run --locked -p openplayer-official-plugins -- --check /path/to/OpenPlayer/apps/desktop/native/assets/plugins target/wasm32-unknown-unknown/release/subtitle_typography.wasm
```

The [GitHub workflow](../.github/workflows/release.yml) validates the Rust workspace on pull requests and main. Pushing a matching `v2.x.y` release tag publishes the manifests and guest after the version check passes. The manifests identify this repository and their release filenames so OpenPlayer can check for newer compatible releases.
