# Native OpenPlayer plugins

These packages target OpenPlayer builds with the current plugin API 2 host panel actions. The Rust catalog emits one bilingual manifest per plugin. Subtitle Typography, Segment Export, IPTV and Multi-Stream Wall run Rust compiled to WebAssembly. Segment Export and IPTV require OpenPlayer 2.1.0 or later. Multi-Stream Wall requires OpenPlayer 2.4.0 or later.

The [Windows x64 providers](gpu/README.md) require the SDK 2.2 native host. Build them against the matching player source before distributing the catalog. Each native manifest needs its same-stem DLL.

## Official catalog

| Plugin | Available through API 2 | Remaining 1.x features |
| --- | --- | --- |
| [Network Stream](../plugins/network-stream) | Opens the native URL dialog, with HLS loading and stream history handled by the player. | Legacy playlist and context menu placements. |
| [Capture Tools](catalog/src/capture-tools.opplugin.json) | SDK 2.2 adds a player context action and assignable screenshot and panel shortcuts. The camera button opens a panel for PNG, JPEG and WebP screenshots and MKV, MP4 and TS recording. The output defaults to the system Downloads folder. | |
| [Subtitle Typography](catalog/src/subtitle-typography.opplugin.json) | **Tracks & Subtitles** gains searchable font previews, size, scale, letter spacing, signed line spacing, position, color, background, outline, shadow and ASS style override. The Rust guest still steps between 80%, 100% and 125% for the quick scale commands. | |
| [XeFG](catalog/src/xefg.opplugin.json) | Runs CUDA XeMFG on Windows x64. The host offers 2×, 4× and 6× with the supported runtime. | See the legacy package below. |
| [DLSS NR](catalog/src/dlssnr.opplugin.json) | Performs neural rendering on Windows x64 with a verified NGX runtime. | See the legacy package below. |
| [IPTV](iptv) | Load a direct HTTP(S) M3U URL, filter channels by group and search by name. Click a channel again to cycle sources. | Offline list cache. |
| [Multi-Stream Wall](views/README.md) | Watch up to 16 local videos and streams, switch audio, arrange tiles, inspect playback statistics and seek local videos together. | WebRTC/WHEP. |
| [Segment Export](segment-export) | Type timestamps or mark positions during playback. Export MP4 or MKV in the capture folder and cancel pending jobs. | Audio-only export, filename controls. |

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

Build each view independently with the [OpenPlayer CLI](https://github.com/AreChen/OpenPlayer/tree/main/tools/plugin-cli). Use a new output directory for each package.

```sh
openplayer-plugin package segment-export target/export-package
openplayer-plugin package iptv target/iptv-package
```

For a desktop build, copy the manifests and Wasm from both CLI outputs alongside the generated files in `apps/desktop/native/assets/plugins/`. The host includes XeFG and DLSS NR on Windows x64. Independent plugins belong in the player's plugins directory and use their own plugin IDs. A repeated bundled ID produces a duplicate-package diagnostic.

```text
segment-export.opplugin.json
segment-export.wasm
iptv.opplugin.json
iptv.wasm
network-stream.opplugin.json
capture-tools.opplugin.json
subtitle-typography.opplugin.json
subtitle-typography.wasm
xefg.opplugin.json
dlssnr.opplugin.json
```

To verify the five original embedded packages, pass its asset directory to the same generator with `--check`. This checks the serialized manifests and compiled guest byte for byte.

```sh
cargo run --locked -p openplayer-official-plugins -- --check /path/to/OpenPlayer/apps/desktop/native/assets/plugins target/wasm32-unknown-unknown/release/subtitle_typography.wasm
```

The [GitHub workflow](../.github/workflows/release.yml) validates the Rust workspace on pull requests and main. Pushing a matching `v2.x.y` release tag publishes only the packages whose manifest version matches the tag. Existing 2.0.0 packages remain available to 2.0 players. The manifests identify this repository and their release filenames so OpenPlayer can check for newer compatible releases.

## Subtitle packages in 2.3.7

Install OpenPlayer 2.3.2 or later first. Subtitle Typography declares its ordered controls, conditional background fields, ranges, steps and palettes in [its manifest](catalog/src/subtitle-typography.opplugin.json). Its Wasm module still handles size shortcuts. AI Subtitles supplies language choices and alternate text in a [separate service package](ai-subtitles/README.md). The player validates bindings and composes timed text with the shared style.
