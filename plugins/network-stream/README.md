# Network Stream

Official OpenPlayer plugin for RTSP, RTMP, and HTTP(S) stream playback.

## Features

- Adds an Open Stream action to the playlist action area.
- Adds an Open Stream action to the player context menu.
- Owns its UI actions through a runtime `plugin.open-network-stream` command.
- Uses OpenPlayer's host-owned network stream dialog from that command.
- Runs in the OpenPlayer worker sandbox and participates in `media.opening`.
- Checks host capability metadata before opening the stream dialog.
- Adds safe mpv HLS demuxer load options for HTTP(S) `.m3u8` live streams.
- Supports localized labels in English and Chinese.
- Stores recent network streams in OpenPlayer's playback database unless
  incognito mode is enabled.

## Supported Protocols

- `rtsp`
- `rtsps`
- `rtmp`
- `rtmps`
- `http`
- `https`

## Build

Run from the repository root:

```powershell
npm run build
```

The package is written to:

```text
dist/NetworkStream_1.5.1.opplugin
```

## Install

Open OpenPlayer's Plugins settings page and install the `.opplugin` package, or
drag the package into the player window.
