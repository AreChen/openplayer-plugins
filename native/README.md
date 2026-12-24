# Native OpenPlayer plugins

## Panel backgrounds · 面板背景

Official plugins inherit the player's background opacity for playback controls and in-player panels. Omit the optional manifest field `panelOpacity`. The official catalog checks this rule for every package. The host draws the background separately from text, icons and artwork.

官方插件统一跟随播放器「设置 → 外观」中的「播放控件与插件面板背景不透明度」，清单中不填写 `panelOpacity`。宿主只调整面板底色，文字、图标和海报保持原有清晰度。官方插件目录在构建时检查这项约定。

## SDK 3 local packages

OpenPlayer 3 uses independent plugin packages. [The API 3 declarations](catalog/v3) extend the existing actions and retain the compatible guest entry points. Each package has its own static guide, permissions, closed input and result schemas, examples and versioned capabilities. Review the package source and permissions before installation. In OpenPlayer 3.1, new plugins installed from Discover or imported from a local `.opplugin` after confirmation start enabled. For MCP installs, `plugin_install` defaults to `enable: true`. Pass `"enable": false` to leave the plugin disabled. This default applies only to first installs. AI access starts off and is controlled separately.

| Package | Capabilities at 1.0.0 unless indicated |
| --- | --- |
| [Network Stream](catalog/v3/network-stream/SKILL.md) | `stream.open` |
| [IPTV](catalog/v3/iptv/SKILL.md) | `iptv.search`, `iptv.search-many`, `iptv.open` |
| [Multi-Stream Wall](catalog/v3/multi-stream-wall/SKILL.md) | `wall.open`, `wall.focus` |
| [Capture Tools](catalog/v3/capture-tools/SKILL.md) | `capture.screenshot`, `capture.start`, `capture.stop` |
| [Video Export](catalog/v3/segment-export/SKILL.md) | `segment.export`, `segment.queue` |
| [Subtitle Typography](catalog/v3/subtitle-typography/SKILL.md) | `typography.scale` |
| [AI Subtitles](catalog/v3/ai-subtitles/SKILL.md) | `subtitles.recognize`, `subtitles.translate`, `subtitles.export`, `subtitles.segments` on Windows x64, macOS and Linux (x64/ARM64) |
| [DLSS NR](catalog/v3/dlssnr/SKILL.md) | `dlssnr.status`, `dlssnr.set` on supported Windows x64 hardware |
| [XeFG](catalog/v3/xefg/SKILL.md) | `xefg.status`, `xefg.set` on supported Windows x64 hardware |
| [LSFG4](gpu/lsfg4/skills/lsfg4/SKILL.md) | `lsfg4.status`, `lsfg4.set` on Windows x64 with a compatible Lossless Scaling installation and Vulkan device |
| [Media Library](media-library/skills/media-library/SKILL.md) | `library.scan` and `library.search` at 2.0.0, plus 20 other `library.*` capabilities for source browsing, metadata, collections, progress, tasks and playback. See the [manifest](media-library/manifest.json). |

Media Library, IPTV, Multi-Stream Wall and Video Export use the [shared guest workspace](media-library/README.md). The API 2 builds share source files while retaining their own manifests and SDK dependencies. Verify every tool example with its own grants, then exercise the packaged plugin in an isolated player profile. Recursive indexing, account authorization and credential storage run on the host. Keep secrets and live account data out of examples, fixtures and release assets.

OpenPlayer 3.6 reads `catalog-v4.json`. Its API 3 manifests include nine languages and an explicit `platforms` list. The current LSFG4, XeFG and DLSS NR DLLs target `windows-x64` only. AI Subtitles and the seven Wasm and manifest-only packages target `windows-x64`, `macos-x64`, `macos-arm64`, `linux-x64` and `linux-arm64`. The player still checks runtime and hardware availability. Compatibility catalogs v2 and v3 retain their original bilingual manifests.

OpenPlayer 3.6 读取 `catalog-v4.json`。其中的 API 3 清单提供九种语言，并通过 `platforms` 声明适用平台。目前 LSFG4、XeFG、DLSS NR 的 DLL 仅适用于 Windows x64。AI 字幕和其余七个插件适用于 Windows x64、macOS x64 和 ARM64、Linux x64 和 ARM64。播放器仍会检查运行环境和硬件是否可用。兼容目录 v2 和 v3 保留原有双语清单。

Run from `native` using Python 3.10 or later. Build the same-stem Wasm, DLL and EXE modules through the existing [workflow](../.github/workflows/release.yml) first. Pass their staged directory with `--modules` as below, or omit that option to read the individual release build directories. Choose a fresh output folder. Add `--media-library` after building the separate media library guest to include that API 3 package.

~~~sh
python -B catalog/test_v3.py
cargo build --locked --manifest-path media-library/Cargo.toml --workspace --release --target wasm32-unknown-unknown
python catalog/build_v3.py target/packages-v3 --media-library
node catalog/test_form_guests.cjs target/packages-v3
python catalog/build-index.py target/catalog-v2.json --local target/packages
python catalog/build-index.py target/catalog-v3.json --local target/packages-v3
python catalog/build_v3.py target/packages-v4 --media-library --lsfg4 --localized
node catalog/test_form_guests.cjs target/packages-v4
python catalog/build-index.py target/catalog-v4.json --local target/packages-v4
openplayer-plugin check target/packages-v4/iptv.opplugin
openplayer-plugin check target/packages-v3/iptv.opplugin
openplayer-plugin check target/packages-v3/multi-stream-wall.opplugin.json
~~~

Each portable `.opplugin` contains only the manifest, its declared guide and any required module. The loose files include a flat `<stem>.SKILL.md` release asset with the same bytes as the guide under `skills/`. Verify `SHA256SUMS` before testing. The offline tests check package contents, permissions, examples, the four-channel IPTV to wall binding, supported platforms, language changes and all three catalog formats. Running these checks leaves playback, hardware availability and external service behavior for a desktop test.

Stable v2 and v3 release tags each select their own package version. The release workflow builds all four API 3 form guests against OpenPlayer v3.6.0. Publish the player tag first. Keep their Wasm files in a separate staging directory when staging modules manually. The v3 index selects API 3 packages older than 3.6.0. The v4 index selects API 3 packages from 3.6.0 onward. Local indexes are fixtures and are never uploaded by the release job.

## API 2 compatibility

These packages target OpenPlayer builds with the current plugin API 2 host panel actions. The Rust catalog emits one bilingual manifest per plugin. Subtitle Typography, Segment Export, IPTV and Multi-Stream Wall run Rust compiled to WebAssembly. Segment Export and IPTV require OpenPlayer 2.1.0 or later. Multi-Stream Wall requires OpenPlayer 2.4.0 or later.

The [Windows x64 providers](gpu/README.md) require the SDK 2.2 native host. Build them against the matching player source before distributing the catalog. Each native manifest needs its same-stem DLL.

## Official catalog

| Plugin | Available through API 2 | Remaining 1.x features |
| --- | --- | --- |
| [Network Stream](../plugins/network-stream) | Opens the native URL dialog, with HLS loading and stream history handled by the player. | Legacy playlist and context menu placements. |
| [Capture Tools](catalog/src/capture-tools.opplugin.json) | SDK 2.2 adds a player context action and assignable screenshot and panel shortcuts. The camera button opens a panel for PNG, JPEG and WebP screenshots and MKV, MP4 and TS recording. The output defaults to the system Downloads folder. | |
| [Subtitle Typography](catalog/src/subtitle-typography.opplugin.json) | **Tracks & Subtitles** gains searchable font previews, size, scale, letter spacing, signed line spacing, position, color, background, outline and shadow. OpenPlayer 3.0 applies edited properties individually to ASS and SSA tracks and keeps inline effects. Reset restores the script styles. The Rust guest still steps between 80%, 100% and 125% for the quick scale commands. | |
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

Keep compatibility packages in a separate build directory. Use the desktop plugin installer to review and activate each package. A repeated ID produces a duplicate-package diagnostic.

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

### Speech service builds

Windows uses the existing managed CPU and CUDA runtimes. Linux and macOS packages contain a native, persistent whisper.cpp worker. Both offer CPU inference and macOS also offers Metal. Download a multilingual model separately. On Unix, apply translation credentials for the session. No credential is saved to disk.

Build in `native/ai-subtitles` with `GGML_NATIVE=OFF WHISPER_DONT_GENERATE_BINDINGS=1 cargo build --release --locked`. Stage each executable as `ai-subtitles.<platform>` in the module directory. The localized catalog selects one checksummed executable. For sideloading, use `ai-subtitles.opplugin` on Windows or `ai-subtitles-<platform>.opplugin` on Unix.
