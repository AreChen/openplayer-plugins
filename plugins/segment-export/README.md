# Segment Export

Official OpenPlayer plugin for exporting selected audio or video segments.

## Features

- Export a bounded audio segment as `wav`, `mp3`, `m4a`, or `flac`.
- Export a bounded video segment as `mp4` or `mkv`.
- Choose the start time, duration, optional file name, and whether to reveal the exported file.
- Uses OpenPlayer's host-managed `openplayer.media.exportSegment` bridge instead of direct filesystem writes.
- Supports localized labels in English and Chinese.

Exports are written by OpenPlayer to:

```text
Downloads/OpenPlayer/Exports
```

Actual codec availability depends on the mpv/ffmpeg build bundled with the host.

## Build

Run from the repository root:

```powershell
npm run build
```

The package is written to:

```text
dist/SegmentExport_1.6.0.opplugin
```

## Install

Open OpenPlayer's Plugins settings page and install the `.opplugin` package, or
drag the package into the player window.
