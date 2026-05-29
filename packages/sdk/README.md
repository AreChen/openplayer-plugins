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

- `openplayer.host`, `openplayer.api`, and `openplayer.capabilities` - host
  version metadata, API compatibility metadata, supported host capability
  discovery, and the current plugin permission list.
  Use these helpers before enabling optional 1.5.1 features in plugins that may
  run on older OpenPlayer builds.
- `openplayer.plugin` - plugin-owned metadata helpers, including a typed
  `getSettings()` snapshot for values declared in `contributes.settings`.
- `openplayer.log` - host-visible plugin runtime logs. Use
  `openplayer.log.info(...)`, `openplayer.log.warn(...)`, and
  `openplayer.log.error(...)` for diagnostics that should appear in
  OpenPlayer's plugin runtime log panel instead of relying on worker console
  output.
- `openplayer.tasks` - host-managed task lifecycle state for long-running
  transcription, translation, analysis, and batch operations. Plugins can start
  tasks, update progress, complete or fail them, react to `cancel` requests, and
  call `markCancelled` after cooperative cancellation.
- `openplayer.artifacts` - plugin-scoped lifecycle helpers for host-managed
  audio clips and frame captures. Use `list`, `info`, `remove`, and `clear` to
  inspect or clean artifacts returned by `openplayer.audio.extractClip` and
  `openplayer.capture.frame` without raw filesystem access. Audio artifacts are
  gated by `audio.extract`; frame artifacts are gated by `mpv.capture`.
- `openplayer.events` - typed runtime event subscription for plugins that only
  want specific playback, media, track, theme, window, or custom view events.
- `openplayer.player` - playback controls such as play, pause, seek, volume,
  speed, loop mode, video fill, subtitle delay, and track selection.
  `openplayer.player.wall` exposes native mpv multi-stream wall tiles for
  plugins that need RTSP, RTMP, HTTP(S), and HLS together. Wall plugins can
  open tiles, update their layout, read telemetry snapshots, temporarily hide
  native tiles with `setVisible(false)` while showing dialogs, and close the
  wall. Telemetry snapshots expose native buffer, bitrate, and optional
  transport latency when the host can bind the displayed frame to transport
  timing. WebRTC/WHEP plugins should render browser `<video>` tiles in their
  view and use `openplayer.network.request` for WHEP HTTP signaling.
  `WallTile.playback` lets wall plugins opt into RTSP latency modes and choose
  TCP or UDP transport with a bounded target buffer.
- `openplayer.media` - media opening hooks, current media state, normalized
  current playback segments, snapshots, and network stream entry points.
- `openplayer.audio` - short managed WAV clip extraction for transcription,
  analysis, and other media-understanding plugins. AI transcription plugins can
  compose `openplayer.media.currentSegment`, `openplayer.audio.extractClip`,
  `openplayer.network.request`, and `openplayer.subtitle.documents.create`
  without provider-specific core code.
  Use `openplayer.media.segmentTimeline` to split the current media into
  bounded, optionally overlapping chunks for batch transcription or analysis.
  For larger clips, use `network.request` `bodyFile` with the artifact path
  returned by `openplayer.audio.extractClip` instead of using `includeBase64`.
- `openplayer.capture` - screenshots, lightweight mpv recording, and managed
  current-frame image artifacts for OCR, visual search, scene tagging, or video
  summary plugins. Frame artifacts returned by `openplayer.capture.frame` can
  be passed to `network.request` as `bodyFile` without granting arbitrary
  filesystem upload access.
- `openplayer.playlist` - playlist state, clear, play-by-index, and
  user-mediated media picking.
- `openplayer.subtitle` - external subtitle picking, current cue reading,
  generated subtitle document management, high-level subtitle style updates,
  delay, and subtitle track selection. `openplayer.subtitle.setStyle` is gated
  by `mpv.subtitleStyle` and maps friendly style fields to the same safe
  subtitle mpv property allowlist used by manifest settings. A transcription or
  translation plugin can call `openplayer.network.request` for its provider and
  then pass a structured `SubtitleCue[]` or generated SRT/VTT/ASS text to
  `openplayer.subtitle.documents.create`.
  Plugin-owned generated documents can be inspected with `documents.list`, read
  back with `documents.read`, updated with `documents.replace`, incrementally
  extended with `documents.appendCues`, and unloaded with `documents.remove`;
  the host only allows a plugin to manage subtitle files from its own managed
  directory. The older `loadGenerated*`, `listGenerated`, `readGenerated`,
  `replaceGenerated*`, `appendGeneratedCues`, and `removeGenerated` helpers
  remain compatibility aliases.
- `openplayer.mpv` - permissioned mpv core controls for safe property writes,
  allowlisted commands, AB loop helpers, OSD text, script messages, and
  plugin-scoped video/audio filters. Declare `mpv.core`, `mpv.osd`,
  `mpv.scriptMessage`, or `mpv.filters` before using the matching helpers.
- `openplayer.storage` - plugin-private redb-backed JSON KV storage with
  manifest-declared defaults and schema metadata for plugin-owned migrations.
- `openplayer.network` - host-mediated HTTP(S) requests gated by
  `network.request`. Use `requestJson` for AI provider, translation, OCR, and
  metadata APIs that accept or return JSON; it still uses the same host-mediated
  `network.request` permission and validation path.
- `openplayer.filesystem` - user-mediated file/directory picking and reveal/open
  helpers gated by filesystem permissions.
- `openplayer.ui` - host-rendered toasts, settings navigation, built-in panel
  opening, and plugin custom view opening/closing.

## Manifest Metadata

Runtime plugins should declare:

```json
{
  "apiVersion": "1",
  "minHostVersion": "1.5.1",
  "author": "Your Name",
  "updateUrl": "https://github.com/you/plugin/releases"
}
```

Runtime event subscriptions are manifest-visible. Declare the events your worker
may receive, then call `openplayer.events.subscribe()` when the plugin wants to
start receiving them:

```json
{
  "runtime": {
    "kind": "webviewJs",
    "entry": "runtime/plugin.js",
    "sandbox": "openplayer-worker",
    "events": ["media.loaded", "playback.snapshot"]
  }
}
```

Example mpv control capability:

```json
{
  "kind": "mpvControl",
  "permissions": ["mpv.core", "mpv.osd", "mpv.filters"]
}
```

```js
if (openplayer.capabilities.hasPermission("mpv.osd")) {
  await openplayer.mpv.showText("Plugin ready", { durationMs: 1500 });
}
```

Custom `sidePanel` views can reference a bounded `number` setting with
`frameOpacitySetting` so users tune how strongly the panel blends over the video
surface.

Custom views also receive a small theme-aware UI class layer. Use `.op-view` on
the root, `.op-surface` for the main panel, `.op-button` or
`.op-button--primary` for commands, `.op-input` and `.op-select` for fields,
and `.op-list-item` plus `.op-badge` for compact selectable lists. These classes
consume host theme tokens such as `--op-accent`, `--op-control`, `--op-text`,
and `--op-line`, so theme plugins and user accent overrides carry into plugin
UI without every plugin recreating button and form CSS.

Use `.op-toolbar` and `.op-spacer` for action rows, `.op-field`, `.op-label`,
and `.op-help` for settings-like controls, `.op-tabs` with `.op-tab` for compact
mode switches, and `.op-progress` plus `.op-empty` for task status and empty
result states. These classes are injected by the host with the same theme
tokens, so reusable plugin UI stays visually aligned with theme plugins.

Plugins that persist state should declare `contributes.storage`. The host
initializes missing `defaults` on install, preserves existing user/plugin values
on upgrade, removes the plugin-private storage on uninstall, and exposes
`openplayer.storage.info()` so runtime code can decide whether it needs to run a
plugin-owned migration:

```json
{
  "contributes": {
    "storage": {
      "version": 2,
      "defaults": {
        "runtime.launchCount": 0,
        "transcript.language": "auto",
        "transcript.queue": []
      }
    }
  }
}
```

```ts
const info = await openplayer.storage.info();
if (info.schemaVersion < info.manifestVersion) {
  const queue = (await openplayer.storage.get("transcript.queue")) ?? [];
  await openplayer.storage.update({
    set: {
      "transcript.queue": queue,
      "transcript.lastMigration": Date.now(),
    },
    remove: ["transcript.legacyQueue"],
  });
  await openplayer.storage.markMigrated();
}
```

Use `openplayer.storage.update({ set, remove })` for migrations, cache index
refreshes, transcription queues, and other plugin-private state changes that
should land as one redb transaction. The host validates all keys and values
before writing, so an invalid entry leaves the existing storage untouched.

There is no current provider-specific AI permission. Transcription,
translation, subtitle cleanup, OCR subtitle extraction, and media-understanding
plugins should compose `openplayer.media.currentSegment`,
`openplayer.audio.extractClip`, `openplayer.capture.frame`,
`openplayer.subtitle.currentCue`, `openplayer.network.request`,
`openplayer.subtitle.documents.create`, player state, and plugin storage
instead of asking for provider-specific core support.

For current-subtitle translation, read only the cue currently selected and
displayed by mpv, send that text through `network.request`, then write a
generated cue track:

```ts
const cue = await openplayer.subtitle.currentCue();
if (cue && cue.start !== null && cue.end !== null) {
  const response = await openplayer.network.request({
    url: "https://api.example.test/translate",
    method: "POST",
    body: JSON.stringify({ text: cue.text, language: "zh-CN" }),
  });
  await openplayer.subtitle.documents.create({
    name: "Translated subtitles",
    format: "vtt",
    cues: [{ start: cue.start, end: cue.end, text: response.text }],
    select: true,
  });
}
```

Use managed artifacts when sending media bytes to a provider. The host only
accepts `bodyFile` paths returned by artifact APIs such as
`openplayer.audio.extractClip` and `openplayer.capture.frame`:

```ts
const frame = await openplayer.capture.frame({ format: "webp" });
const response = await openplayer.network.request({
  url: "https://api.example.test/vision",
  method: "POST",
  bodyFile: {
    path: frame.path,
    contentType: frame.mimeType,
  },
});
```

Clean up generated media artifacts after uploads or failed jobs so app data
does not accumulate indefinitely:

```ts
const artifacts = await openplayer.artifacts.list({ kind: "frameCapture" });
for (const artifact of artifacts) {
  await openplayer.artifacts.remove(artifact.path);
}

const cleanup = await openplayer.artifacts.clear({ kind: "audioClip" });
await openplayer.log.info(`Removed ${cleanup.removedCount} audio artifacts`);
```

Use `openplayer.subtitle.documents` as the default document lifecycle API for
generated subtitles. It accepts either standard subtitle text or structured
`SubtitleCue[]` segments and keeps creation, readback, replacement, incremental
append, and removal under one namespace.

Use `SubtitleCue[]` when a provider returns timestamped segments:

```ts
const cues = transcript.segments.map((segment) => ({
  start: segment.start,
  end: segment.end,
  text: segment.text,
}));

await openplayer.subtitle.documents.create({
  name: "AI Transcript",
  format: "vtt",
  cues,
  select: true,
});
```

For real-time transcription, create the track once with
`subtitle.documents.create`, then call
`subtitle.documents.appendCues(trackId, { cues })` as new segments arrive. The
host appends to the same plugin-owned subtitle file and reloads the mpv subtitle
track, so the plugin does not need to rebuild the full transcript on every
chunk. The older `loadGeneratedCues` and `appendGeneratedCues` helpers remain as
compatibility aliases.

For review or translation passes, read back the plugin-owned generated track
without storing a duplicate subtitle copy:

```ts
const tracks = await openplayer.subtitle.documents.list();
const transcript = tracks.find((track) => track.selected);
if (transcript) {
  const current = await openplayer.subtitle.documents.read(transcript.id);
  await openplayer.subtitle.documents.replace(transcript.id, {
    name: "Edited Transcript",
    format: "vtt",
    cues: (current.cues ?? []).map((cue) => ({ ...cue, text: cue.text.trim() })),
  });
}
```

Document `trackId` values are the current mpv subtitle track ids returned by
`documents.list`, not stable database ids. Store semantic workflow state in
`openplayer.storage` when a plugin needs resumable queues or migration metadata.
