# Multi-Stream Wall

OpenPlayer official plugin for watching multiple RTSP, RTMP, HTTP(S), HLS, and
WebRTC/WHEP streams at the same time in a proportional split-screen monitor wall.

## Features

- Add multiple stream URLs at once, one URL per line.
- Dynamically chooses a grid layout that keeps each viewport close to 16:9.
- Uses OpenPlayer's native mpv wall API for RTSP, RTMP, HTTP(S), and HLS streams.
- Uses browser WebRTC tiles for WHEP endpoints. `whep://host/path`,
  `wheps://host/path`, and HTTP(S) URLs whose path contains `/whep` are treated
  as WHEP endpoints.
- Displays optional latency and bitrate telemetry in the upper-left corner of every tile.
- Stores the stream list in OpenPlayer plugin storage.
- Uses the current OpenPlayer accent color in the plugin UI.

## Notes

The custom view manages the layout and telemetry UI. Native stream decoding is
handled by mpv child views created by OpenPlayer. WHEP decoding is handled by
the system WebView through `RTCPeerConnection`.

## 中文

OpenPlayer 官方多路流媒体墙插件，可在同一个窗口中按比例分屏播放多条 RTSP、
RTMP、HTTP(S)、HLS 和 WebRTC/WHEP 网络流，并在每个小窗口左上角显示可选的缓存和码率信息。

插件视图负责布局和信息显示。原生网络流由 OpenPlayer 创建的 mpv 子视口解码；
WHEP 端点由系统 WebView 的 `RTCPeerConnection` 解码。
