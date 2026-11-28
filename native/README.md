# Native OpenPlayer plugins

These packages target OpenPlayer builds that include plugin API 2. The Rust catalog generates a bilingual manifest for each plugin. Network Stream and Capture Tools call one native host action each. Subtitle Typography also runs portable Rust code compiled to WebAssembly.

## Official catalog

| Plugin | Available through API 2 | Remaining 1.x features |
| --- | --- | --- |
| [Network Stream](../plugins/network-stream) | Opens the native URL dialog, with HLS loading and stream history handled by the player. | Legacy playlist and context menu placements. |
| [Capture Tools](../plugins/capture-tools) | Saves a PNG of the current video to the OpenPlayer folder under Pictures. | Recording, format selection, output folder preferences and revealing the output. |
| [Subtitle Typography](../plugins/subtitle-typography) | Decrease, reset or increase the subtitle scale. The Rust guest reads the current scale from mpv and steps between 80%, 100% and 125%. | Continuous scale adjustment, font, size, spacing, position, color, outline and shadow settings. |
| [IPTV Channel Switcher](../plugins/iptv-channel-switcher) | Pending | Fetching channel lists, caching, search and source switching. |
| [Multi-Stream Wall](../plugins/multi-stream-wall) | Pending | Multi-tile mpv playback, WebRTC/WHEP, per-source controls and telemetry. |
| [Segment Export](../plugins/segment-export) | Pending | Time range selection, audio/video export jobs, filename and destination controls. |

Two experimental plugins live in separate repositories. [DLSSNR](https://github.com/AreChen/openplayer-dlssnr) needs a host video-frame interface and a compatible NVIDIA GPU. [XeFG](https://github.com/AreChen/openplayer-xefg) needs frame delivery and D3D12 presentation for frame generation. Both currently target the 1.x Windows host.

## Build and verify

Run these commands from this directory. Rustup reads the pinned compiler and WebAssembly target from `rust-toolchain.toml`.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked -p subtitle-typography --release --target wasm32-unknown-unknown
cargo run --locked -p openplayer-official-plugins -- target/packages target/wasm32-unknown-unknown/release/subtitle_typography.wasm
```

OpenPlayer embeds these three packages with the desktop app. For a desktop build, copy the two standalone manifests and the subtitle manifest with its companion module to `apps/desktop/native/assets/plugins/`. Independent plugins belong in the player's plugins directory and use their own plugin IDs. A repeated bundled ID produces a duplicate-package diagnostic.

```text
network-stream.opplugin.json
capture-tools.opplugin.json
subtitle-typography.opplugin.json
subtitle-typography.wasm
```

To verify a player's embedded files, pass its asset directory to the same generator with `--check`. This checks the serialized manifests and compiled guest byte for byte.

```sh
cargo run --locked -p openplayer-official-plugins -- --check /path/to/OpenPlayer/apps/desktop/native/assets/plugins target/wasm32-unknown-unknown/release/subtitle_typography.wasm
```

The [GitHub workflow](../.github/workflows/release.yml) validates the Rust workspace on pull requests and main. Pushing a matching `v2.x.y` release tag publishes the manifests and guest after the version check passes.
