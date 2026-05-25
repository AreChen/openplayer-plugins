# OpenPlayer Plugin SDK

Type definitions for OpenPlayer `webviewJs` runtime plugins.

Runtime plugins do not need to bundle the SDK. OpenPlayer injects the
`openplayer` global into the worker sandbox. Use this package for authoring
types. If you use a bundler later, `defineOpenPlayerPlugin` is available as a
tiny optional helper.

```js
/// <reference path="../../packages/sdk/index.d.ts" />

openplayer.commands.register("plugin.example", async () => {
  await openplayer.player.togglePlayback();
});
```

## API Groups

- `openplayer.player` - playback controls such as play, pause, seek, volume,
  speed, loop mode, video fill, subtitle delay, and track selection.
  `openplayer.player.wall` exposes native mpv multi-stream wall tiles for
  plugins that need RTSP, RTMP, HTTP(S), and HLS together. Wall plugins can
  open tiles, update their layout, read telemetry snapshots, temporarily hide
  native tiles with `setVisible(false)` while showing dialogs, and close the
  wall. WebRTC/WHEP plugins should render browser `<video>` tiles in their view
  and use `openplayer.network.request` for WHEP HTTP signaling.
- `openplayer.media` - media opening hooks, current media state, snapshots, and
  network stream entry points.
- `openplayer.playlist` - playlist state, clear, play-by-index, and
  user-mediated media picking.
- `openplayer.subtitle` - external subtitle picking, delay, and subtitle track
  selection.
- `openplayer.capture` - screenshots and lightweight mpv recording.
- `openplayer.storage` - plugin-private redb-backed JSON KV storage.
- `openplayer.network` - host-mediated HTTP(S) requests gated by
  `network.request`.
- `openplayer.filesystem` - user-mediated file/directory picking and reveal/open
  helpers gated by filesystem permissions.
- `openplayer.ui` - host-rendered toasts, settings navigation, built-in panel
  opening, and plugin custom view opening/closing.

## Manifest Metadata

Runtime plugins should declare:

```json
{
  "apiVersion": "1",
  "minHostVersion": "1.3.2",
  "author": "Your Name",
  "updateUrl": "https://github.com/you/plugin/releases"
}
```
