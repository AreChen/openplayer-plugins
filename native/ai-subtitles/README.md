# AI Subtitles

OpenPlayer 3.6 supports Windows x64, Linux and macOS on x64 and ARM64. The catalog selects the matching worker. For manual installation on Linux or macOS, use the package with your platform suffix. The Unix worker embeds whisper.cpp, reuses the model across requests and runs on CPU with optional Metal on macOS. Download a multilingual speech model in the studio. Use session-only credentials for translation on Unix.

OpenPlayer 2.3.1 can remember a translation key in Windows Credential Manager. The worker receives the key only for translation and never saves it. To change services, edit the connection in Subtitle Studio. Changing the endpoint drops the previous key. Reset service removes the saved connection. Private playback uses temporary edits.

The original Windows x64 plugin uses the OpenPlayer 2.3 service protocol. The service protocol in src/service.rs is pinned to OpenPlayer SDK 2.3.0 (MIT) so publishing does not depend on unreleased host sources. Maintainers can refresh it with `./prepare.ps1 -Player <player-checkout>`. Install AI Subtitles from Discover on OpenPlayer 2.3.2 or later. The marketplace worker supports translation. Use the local speech panel in a compatible player to download a runtime and model separately. Use `cargo test --locked` and the player's `openplayer-plugin package` command. The player supplies the permission UI. Speech assets ship separately from the player.

The worker accepts timed cues or mono PCM over stdin. It runs whisper.cpp locally and sends only text and instructions to the chosen Responses endpoint when translation is enabled. Keep credentials out of configuration files and logs. The tests use a temporary loopback server and require no API key.

## Windows x64 installation

The marketplace installs only the manifest and service executable. On builds supporting local import, drop the standalone `.opplugin` archive into the player, review its permissions, and install. This package contains the same two files. The executable inside is a Windows worker started by the player. Installing, upgrading or opening the plugin never downloads a speech model or runtime. Rescan and approve an updated executable before using it.

Translation of existing subtitles needs only a Responses endpoint. For local recognition, select CPU or a specific CUDA device and download its runtime. Choose a model separately. Tiny is a good starting point on CPU and Large v3 Turbo Q5 on CUDA. All devices share downloaded models. Choose **Original only** for offline transcription.

Open the sparkles button in the playback bar to start or stop subtitles and change the source, language, model or translation target. Recognition uses the selected audio track of a local file or a Jellyfin video playing through the media library in OpenPlayer 3.1. The player extracts short audio segments through its active relay. The worker receives PCM without the stream URL or Jellyfin token. Use the studio to manage downloads and connection settings. A failed translation leaves the transcript visible. When removing the last speech plugin, choose whether to keep official runtimes and models for reuse.

With automatic language detection, the worker splits sustained pauses and detects each phrase separately. Music can obscure pauses and language changes. With a streaming-capable host, the official whisper.cpp backend emits each finalized speech segment from its callback. Text translation runs alongside recognition. Responses SSE deltas update the current cue in place. Older hosts and JSON-only services still work with complete replies.

## Build

Use PowerShell 7 and the static CRT to create the lightweight Windows x64 plugin archive.

~~~powershell
$env:RUSTFLAGS = '-Ctarget-feature=+crt-static'
cargo build --release --locked
./build-pack.ps1
~~~

The Rust service loads the [whisper.cpp b5907](https://github.com/ggml-org/whisper.cpp/releases/tag/b5907) C API and reuses the context across audio requests. One worker holds the speech model. Recent hosts can dispatch timed text to a separate worker so speech continues while translations are pending. Custom DLLs outside the two pinned digests use the CLI path. When changing whisper.cpp, update the hashes, ABI in src/engine.rs and host runtime downloads together. Verify consecutive requests on CPU and each CUDA device.

## Caption presentation in 2.3.7

Install OpenPlayer 2.3.2 or later before importing this package. The manifest supplies the source, language, target and display choices. The Rust worker optionally returns a second pair of strings with Unicode punctuation replaced by spaces, preserving line breaks and music symbols. Translation continues to use the original text. The host can switch between the pairs for playback and export without restarting the worker.
