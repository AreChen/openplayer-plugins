# Multi-Stream Wall

OpenPlayer official plugin for watching multiple RTSP, RTMP, HTTP(S), HLS, and
WebRTC/WHEP streams at the same time in a proportional split-screen monitor wall.

## Features

- Add multiple stream URLs at once, one URL per line.
- Dynamically chooses a grid layout that keeps each viewport close to 16:9.
- Uses OpenPlayer's native mpv wall API for RTSP, RTMP, HTTP(S), and HLS streams.
- Uses browser WebRTC tiles for WHEP endpoints. `whep://host/path`,
  `wheps://host/path`, HTTP(S) URLs whose path contains `/whep`, and MediaMTX
  WebRTC page URLs on port `8889` are treated as WHEP endpoints.
- Falls back to the matching `rtsp://host:8554/path` stream when a MediaMTX WHEP
  endpoint rejects the WebRTC offer because the source codec is not supported by
  the WebView.
- Displays telemetry in the upper-left corner of every tile. Native mpv tiles
  report demuxer buffer and bitrate, plus RTCP/RTP transport latency when the
  OpenPlayer host can provide a frame-bound value. WebRTC/WHEP tiles report
  frame latency when browser frame metadata exposes capture time, plus ICE RTT,
  jitter-buffer delay, and bitrate.
- Stores the stream list in OpenPlayer plugin storage.
- Lets the view choose RTSP playback tuning. The default is stable TCP with a
  600 ms target buffer; the dialog can switch to lower-buffer balanced or
  aggressive modes, UDP, or disable RTSP tuning.
- Uses the current OpenPlayer accent color in the plugin UI.

## Notes

The custom view manages the layout and telemetry UI. Native stream decoding is
handled by mpv child views created by OpenPlayer. WHEP decoding is handled by
the system WebView through `RTCPeerConnection`, using MediaMTX-compatible
`OPTIONS`, SDP offer, and trickle ICE signaling.

## 中文

OpenPlayer 官方多路流媒体墙插件，可在同一个窗口中按比例分屏播放多条 RTSP、
RTMP、HTTP(S)、HLS 和 WebRTC/WHEP 网络流，并在每个小窗口左上角显示可选的传输信息、缓存和码率信息。

插件视图负责布局和信息显示。原生网络流由 OpenPlayer 创建的 mpv 子视口解码；
WHEP 端点由系统 WebView 的 `RTCPeerConnection` 解码。只有主程序或浏览器提供
帧级时间绑定时，插件才显示端到端或 RTCP/RTP 传输延迟。
