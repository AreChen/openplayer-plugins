# Capture Tools

Official OpenPlayer plugin for screenshots and lightweight video recording.

## Features

- Save screenshots from the current video frame.
- Start and stop lightweight recording.
- Choose screenshot format: `png`, `jpg`, or `webp`.
- Choose recording container: `mkv`, `mp4`, or `ts` (`mkv` is the safest default).
- Choose a custom save directory for screenshots and recordings.
- Open the configured save directory from the plugin settings.
- Optionally reveal the saved file after capture.
- Supports localized labels in English and Chinese.

Recording uses OpenPlayer's native mpv capture bridge. Local files and
HTTP/HTTPS streams are clipped with mpv `dump-cache`; live protocols such as
RTSP, RTMP, SRT, and UDP use mpv `stream-record`. This keeps the plugin light
and efficient, but it does not transcode video. The selected container is used
for output, and compatibility depends on the source codec and mpv muxer support.

## Build

Run from the repository root:

```powershell
npm run build
```

The package is written to:

```text
dist/CaptureTools_1.6.0.opplugin
```

## Install

Open OpenPlayer's Plugins settings page and install the `.opplugin` package, or
drag the package into the player window.
