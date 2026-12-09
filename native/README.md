# Native OpenPlayer plugins

These packages target OpenPlayer builds that include plugin API 2. The Rust catalog emits one bilingual manifest per plugin. Network Stream, Capture Tools, XeFG and DLSS NR each declare one host action. Subtitle Typography also runs portable Rust code compiled to WebAssembly.

## Official catalog

| Plugin | Available through API 2 | Remaining 1.x features |
| --- | --- | --- |
| [Network Stream](../plugins/network-stream) | Opens the native URL dialog, with HLS loading and stream history handled by the player. | Legacy playlist and context menu placements. |
| [Capture Tools](../plugins/capture-tools) | Saves a PNG of the current video to the OpenPlayer folder under Pictures. | Recording, format selection, output folder preferences and revealing the output. |
| [Subtitle Typography](../plugins/subtitle-typography) | Decrease, reset or increase the subtitle scale. The Rust guest reads the current scale from mpv and steps between 80%, 100% and 125%. | Continuous scale adjustment, font, size, spacing, position, color, outline and shadow settings. |
| [XeFG](catalog/src/xefg.opplugin.json) | Opens the host's CUDA XeMFG settings on Windows x64. The host offers 2×, 4× and 6× with the supported runtime. | See the legacy package below. |
| [DLSS NR](catalog/src/dlssnr.opplugin.json) | Opens the host's DLSS NR settings on Windows x64. | See the legacy package below. |
| [IPTV Channel Switcher](../plugins/iptv-channel-switcher) | Pending | Fetching channel lists, caching, search and source switching. |
| [Multi-Stream Wall](../plugins/multi-stream-wall) | Pending | Multi-tile mpv playback, WebRTC/WHEP, per-source controls and telemetry. |
| [Segment Export](../plugins/segment-export) | Pending | Time range selection, audio/video export jobs, filename and destination controls. |

Capture Tools and Subtitle Typography declare optional controls for their actions in the playback bar. Users can show them in **Settings → Plugins**. The XeFG and DLSS NR controls open their corresponding settings panels and start visible on Windows x64. Each profile remembers the user's visibility choices. [Playback bar controls](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md#playback-bar-controls)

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

The [GitHub workflow](../.github/workflows/release.yml) validates the Rust workspace on pull requests and main. Pushing a matching `v2.x.y` release tag publishes the manifests and guest after the version check passes.
