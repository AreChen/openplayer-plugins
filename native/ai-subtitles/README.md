# AI Subtitles

OpenPlayer 2.3.1 can remember a translation key in Windows Credential Manager. The worker receives the key only for translation and never saves it. To change services, edit the connection in Subtitle Studio. Changing the endpoint drops the previous key. Reset service removes the saved connection. Private playback uses temporary edits.

Official Windows x64 OpenPlayer 2.3 Service plugin. The service protocol in src/service.rs is pinned to OpenPlayer SDK 2.3.0 (MIT) so publishing does not depend on unreleased host sources. Maintainers can refresh it with `./prepare.ps1 -Player <player-checkout>`. Install AI Subtitles from Discover on OpenPlayer 2.3.0 or later. The marketplace worker supports translation. For local speech recognition, install the optional Offline package. Use `cargo test --locked` and the player's `openplayer-plugin package` command. The player supplies the permission UI. Speech assets ship separately from the player.

The worker accepts timed cues or mono PCM over stdin. It runs whisper.cpp locally and sends only text and instructions to the chosen Responses endpoint when translation is enabled. Keep credentials out of configuration files and logs. The tests use a temporary loopback server and require no API key.

## Windows x64 installers

Build the worker using the static CRT. With PowerShell 7, NSIS and the MSVC redistributables installed, run these from this directory with the pinned protocol.

~~~powershell
$env:RUSTFLAGS = '-Ctarget-feature=+crt-static'
cargo build --release --locked
./build-pack.ps1
$kit = ./restore-windows-speech.ps1
./build-pack.ps1 -SpeechKit $kit
~~~

Text contains only the plugin. Offline also includes the verified CPU engine, model and licenses. Both installers target the current user's OpenPlayer storage. Rescan or restart the player before enabling the plugin. An existing Tiny model is preserved. Translation requires a Responses endpoint even when using the Offline installer.
