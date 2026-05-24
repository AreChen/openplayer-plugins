# Network Stream

Official OpenPlayer plugin for RTSP, RTMP, and HTTP(S) stream playback.

## Features

- Adds an Open Stream action to the playlist action area.
- Adds an Open Stream action to the player context menu.
- Uses OpenPlayer's host-owned network stream dialog.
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
dist/NetworkStream_1.0.0.opplugin
```

## Install

Open OpenPlayer's Plugins settings page and install the `.opplugin` package, or
drag the package into the player window.
