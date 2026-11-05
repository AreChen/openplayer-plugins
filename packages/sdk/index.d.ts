export type JsonValue =
  | null
  | boolean
  | number
  | string
  | JsonValue[]
  | { [key: string]: JsonValue };

export type LoopMode = "off" | "one" | "all";
export type TrackKind = "audio" | "video" | "subtitle";

export interface MediaItem {
  id: string;
  name: string;
  path: string;
}

export interface MpvTrack {
  id: number;
  kind: TrackKind;
  title: string | null;
  language: string | null;
  codec: string | null;
  selected: boolean;
  external: boolean;
}

export interface MpvSnapshot {
  path: string | null;
  status: string;
  position: number;
  duration: number;
  volume: number;
  speed: number;
  paused: boolean;
  ended: boolean;
  tracks: MpvTrack[];
}

export interface NetworkRequestArgs {
  url: string;
  method?: "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS";
  headers?: Record<string, string>;
  body?: string;
  bodyFile?: NetworkRequestBodyFile;
  timeoutMs?: number;
  responseType?: "text" | "base64";
}

export interface NetworkRequestBodyFile {
  path: string;
  contentType?: string;
}

export interface NetworkResponse {
  url: string;
  status: number;
  ok: boolean;
  headers: Record<string, string>;
  text: string;
  bodyBase64?: string;
}

export interface NetworkJsonRequestArgs extends Omit<NetworkRequestArgs, "body" | "responseType"> {
  body?: JsonValue;
}

export interface NetworkJsonResponse<T extends JsonValue = JsonValue> extends NetworkResponse {
  json: T | null;
}

export type GeneratedSubtitleFormat = "srt" | "vtt" | "ass" | "ssa" | "sub";

export interface GeneratedSubtitleInput {
  name?: string;
  format: GeneratedSubtitleFormat;
  content: string;
  select?: boolean;
}

export type GeneratedSubtitleCueFormat = "srt" | "vtt";

export interface SubtitleCue {
  start: number;
  end: number;
  text: string;
}

export interface GeneratedSubtitleCuesInput {
  name?: string;
  format: GeneratedSubtitleCueFormat;
  cues: SubtitleCue[];
  select?: boolean;
}

export interface AppendGeneratedSubtitleCuesInput {
  cues: SubtitleCue[];
  select?: boolean;
}

export type SubtitleDocumentWriteInput =
  | {
      name?: string;
      format: GeneratedSubtitleFormat;
      content: string;
      cues?: never;
      select?: boolean;
    }
  | {
      name?: string;
      format: GeneratedSubtitleCueFormat;
      cues: SubtitleCue[];
      content?: never;
      select?: boolean;
    };

export interface SubtitleDocumentAppendInput {
  cues: SubtitleCue[];
  select?: boolean;
}

export interface GeneratedSubtitleResult {
  path: string;
  snapshot: MpvSnapshot;
}

export interface GeneratedSubtitleTrack {
  id: number;
  title: string | null;
  language: string | null;
  codec: string | null;
  selected: boolean;
  path: string;
}

export interface GeneratedSubtitleReadResult {
  track: GeneratedSubtitleTrack;
  format: GeneratedSubtitleFormat;
  content: string;
  cues: SubtitleCue[] | null;
}

export type SubtitleDocumentResult = GeneratedSubtitleResult;
export type SubtitleDocumentTrack = GeneratedSubtitleTrack;
export type SubtitleDocumentReadResult = GeneratedSubtitleReadResult;

export interface CurrentSubtitleCue {
  trackId: number;
  title: string | null;
  language: string | null;
  start: number | null;
  end: number | null;
  text: string;
}

export interface SubtitleStylePatch {
  fontFamily?: string;
  fontSize?: number;
  scale?: number;
  position?: number;
  color?: string;
  spacing?: number;
  outlineSize?: number;
  shadowOffset?: number;
}

export type AudioClipChannels = "mono" | "stereo";
export type AudioClipSampleRate = 16000 | 24000 | 48000;

export interface AudioClipExtractInput {
  start?: number;
  duration?: number;
  sampleRate?: AudioClipSampleRate;
  channels?: AudioClipChannels;
  includeBase64?: boolean;
}

export interface AudioClipArtifact {
  path: string;
  format: "wav";
  mimeType: "audio/wav";
  start: number;
  duration: number;
  sampleRate: AudioClipSampleRate;
  channels: AudioClipChannels;
  sizeBytes: number;
  bodyBase64?: string;
}

export type CaptureImageFormat = "png" | "jpg" | "webp";

export interface CaptureFrameInput {
  format?: CaptureImageFormat;
  includeBase64?: boolean;
}

export interface CaptureFrameArtifact {
  path: string;
  format: CaptureImageFormat;
  mimeType: "image/png" | "image/jpeg" | "image/webp";
  sizeBytes: number;
  bodyBase64?: string;
}

export type PluginArtifactKind = "audioClip" | "frameCapture";

export interface PluginArtifactInfo {
  kind: PluginArtifactKind;
  path: string;
  fileName: string;
  mimeType: "audio/wav" | "image/png" | "image/jpeg" | "image/webp";
  sizeBytes: number;
  createdAtMs: number | null;
  modifiedAtMs: number | null;
}

export interface PluginArtifactListInput {
  kind?: PluginArtifactKind;
}

export interface PluginArtifactClearInput {
  kind?: PluginArtifactKind;
}

export interface PluginArtifactRemoveResult {
  removed: boolean;
  bytesFreed: number;
}

export interface PluginArtifactClearResult {
  removedCount: number;
  bytesFreed: number;
}

export interface MediaSegmentInput {
  start?: number;
  before?: number;
  duration?: number;
}

export interface MediaSegment {
  media: MediaItem;
  position: number;
  mediaDuration: number;
  start: number;
  end: number;
  duration: number;
  clip: {
    start: number;
    duration: number;
  };
}

export interface MediaSegmentTimelineInput {
  start?: number;
  end?: number;
  duration?: number;
  overlap?: number;
  maxSegments?: number;
}

export interface MediaSegmentTimeline {
  media: MediaItem;
  position: number;
  mediaDuration: number;
  start: number;
  end: number;
  duration: number;
  segmentDuration: number;
  overlap: number;
  truncated: boolean;
  segments: MediaSegment[];
}

export type MediaSegmentExportKind = "audio" | "video";
export type AudioSegmentExportFormat = "wav" | "mp3" | "m4a" | "flac";
export type VideoSegmentExportFormat = "mp4" | "mkv";
export type MediaSegmentExportFormat = AudioSegmentExportFormat | VideoSegmentExportFormat;

export interface MediaSegmentExportInput {
  kind: MediaSegmentExportKind;
  format?: MediaSegmentExportFormat;
  start: number;
  duration: number;
  fileName?: string;
  openFolder?: boolean;
}

export interface MediaSegmentExportResult {
  path: string;
  kind: MediaSegmentExportKind;
  format: MediaSegmentExportFormat;
  mimeType: string;
  start: number;
  duration: number;
  sizeBytes: number;
}

export interface HostInfo {
  name: "OpenPlayer";
  version: string;
}

export type PluginTaskStatus = "running" | "cancelRequested" | "completed" | "failed" | "cancelled";

export interface PluginTaskStartInput {
  title: string;
  detail?: string | null;
  progress?: number | null;
  cancellable?: boolean;
  metadata?: JsonValue;
}

export interface PluginTaskUpdateInput {
  title?: string;
  detail?: string | null;
  progress?: number | null;
  cancellable?: boolean;
  metadata?: JsonValue;
}

export interface PluginTaskSnapshot {
  id: string;
  pluginId: string;
  title: string;
  detail: string | null;
  status: PluginTaskStatus;
  progress: number | null;
  cancellable: boolean;
  createdAtMs: number;
  updatedAtMs: number;
  metadata: JsonValue | null;
  result: JsonValue | null;
  error: string | null;
}

export interface ApiCompatibility {
  sdkVersion: string;
  hostVersion: string;
  minHostVersion: string;
  compatibility: string;
}

export type HostCapability =
  | "app.ready"
  | "api.compatibility"
  | "events.subscribe"
  | "plugin.commands"
  | "plugin.logs"
  | "plugin.settings"
  | "plugin.artifacts"
  | "plugin.storage"
  | "plugin.tasks"
  | "plugin.views"
  | "player.playback"
  | "player.tracks"
  | "player.snapshot"
  | "playlist.read"
  | "playlist.write"
  | "media.openStream"
  | "media.segments"
  | "media.segmentExport"
  | "audio.extractClip"
  | "capture.frame"
  | "mpv.loadOptions"
  | "mpv.capture"
  | "mpv.wall"
  | "mpv.core"
  | "mpv.filters"
  | "mpv.filters.audio"
  | "mpv.abLoop"
  | "mpv.osd"
  | "mpv.scriptMessage"
  | "network.request"
  | "network.json"
  | "filesystem.pick"
  | "filesystem.reveal"
  | "subtitle.external"
  | "subtitle.read"
  | "subtitle.style"
  | "subtitle.documents"
  | "subtitle.generated"
  | "subtitle.cues"
  | "ui.toast"
  | "ui.panels"
  | "ui.permissionRisk"
  | "native.process"
  | "native.videoPlan"
  | "native.video"
  | "native.video.autoFrameRate"
  | "ui.settings";

export type PluginPermission =
  | "native.process"
  | "native.video"
  | "mpv.subtitleStyle"
  | "mpv.loadOptions"
  | "mpv.capture"
  | "mpv.wall"
  | "mpv.core"
  | "mpv.filters"
  | "mpv.osd"
  | "mpv.scriptMessage"
  | "media.openStream"
  | "media.export"
  | "filesystem.pick"
  | "filesystem.reveal"
  | "network.request"
  | "audio.extract"
  | "subtitle.read"
  | "subtitle.write";

export interface HostCapabilities {
  list(): HostCapability[];
  has(capability: HostCapability | string): boolean;
  permissions(): PluginPermission[];
  hasPermission(permission: PluginPermission | string): boolean;
}

export interface WallTile {
  id: string;
  url: string;
  title?: string;
  x: number;
  y: number;
  width: number;
  height: number;
  muted?: boolean;
  playback?: WallPlaybackOptions;
}

export type WallLatencyMode = "off" | "stable" | "balanced" | "aggressive";

export type WallRtspTransport = "tcp" | "udp";

export interface WallPlaybackOptions {
  latencyMode?: WallLatencyMode;
  rtspTransport?: WallRtspTransport;
  bufferMs?: number;
}

export interface WallTileLayout {
  id: string;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface WallTileSnapshot {
  id: string;
  url: string;
  title: string | null;
  status: string;
  latencySeconds: number | null;
  bufferSeconds: number | null;
  bitrateBps: number | null;
  transportLatencyMs: number | null;
  transportLatencySource: string | null;
  message: string | null;
}

export type PluginRuntimeEventName =
  | "app.ready"
  | "media.opening"
  | "media.loaded"
  | "playback.snapshot"
  | "playback.started"
  | "playback.paused"
  | "playback.ended"
  | "playback.stopped"
  | "playback.seeked"
  | "playback.volumeChanged"
  | "playback.speedChanged"
  | "tracks.changed"
  | "playlist.changed"
  | "recording.changed"
  | "theme.changed"
  | "window.fullscreenChanged"
  | "plugin.view.opened"
  | "plugin.view.closed";

export type MpvCorePropertyName =
  | "pause"
  | "mute"
  | "deinterlace"
  | "volume"
  | "speed"
  | "sub-delay"
  | "audio-delay"
  | "ab-loop-a"
  | "ab-loop-b"
  | "brightness"
  | "contrast"
  | "saturation"
  | "gamma"
  | "hue"
  | "panscan"
  | "video-rotate"
  | "loop-file"
  | "aid"
  | "sid"
  | "vid";

export type MpvCorePropertyValue = boolean | number | string;

export type MpvCommandName =
  | "seek"
  | "frame-step"
  | "frame-back-step"
  | "playlist-next"
  | "playlist-prev"
  | "chapter-next"
  | "chapter-prev"
  | "playlist-shuffle"
  | "show-text"
  | "script-message";

export type MpvCommandArg = string | number | boolean;

export type MpvVideoFilterName = "eq" | "hflip" | "vflip";
export type MpvAudioFilterName = "volume";

export interface MpvEqFilterParams {
  brightness?: number;
  contrast?: number;
  saturation?: number;
  gamma?: number;
  hue?: number;
}

export type MpvVideoFilterParams = MpvEqFilterParams | Record<string, never>;

export interface MpvVolumeFilterParams {
  gainDb?: number;
}

export type MpvAudioFilterParams = MpvVolumeFilterParams;

export interface PluginMediaOpenPayload {
  path: string;
  name: string;
  source: "file" | "stream" | "history" | "playlist";
  isStream: boolean;
  loadOptions: Record<string, string>;
}

export interface PluginMediaOpenResult {
  path?: string;
  name?: string;
  loadOptions?: Record<string, string>;
}

export interface PluginRuntimeActionContext {
  plugin: {
    id: string;
    name: string;
    version: string;
  };
  action: {
    id: string;
    label: string;
    placement: string;
  };
  command: `plugin.${string}`;
  args: Record<string, JsonValue>;
}

export type PluginSettingsSnapshotValue = boolean | number | string;
export type PluginSettingsSnapshot = Record<string, PluginSettingsSnapshotValue>;

export interface PluginStorageInfo {
  pluginId: string;
  schemaVersion: number;
  manifestVersion: number;
  totalBytes: number;
  maxValueBytes: number;
  keys: string[];
}

export interface PluginStorageListInput {
  prefix?: string;
  limit?: number;
}

export interface PluginStorageUpdate {
  set?: Record<string, JsonValue>;
  remove?: string[];
}

export interface PluginStorageContribution {
  version: number;
  defaults?: Record<string, JsonValue>;
}

export type PluginUiClassName =
  | "op-view"
  | "op-surface"
  | "op-stack"
  | "op-row"
  | "op-section"
  | "op-toolbar"
  | "op-spacer"
  | "op-button"
  | "op-button--primary"
  | "op-button--ghost"
  | "op-button--danger"
  | "op-icon-button"
  | "op-input"
  | "op-select"
  | "op-textarea"
  | "op-slider"
  | "op-switch"
  | "op-switch__thumb"
  | "op-field"
  | "op-label"
  | "op-help"
  | "op-divider"
  | "op-tabs"
  | "op-tab"
  | "op-progress"
  | "op-list"
  | "op-list-item"
  | "op-badge"
  | "op-empty"
  | "op-table"
  | "op-kbd"
  | "op-muted";

export type NativeTargetPlatform = "windows-x86_64" | "windows-aarch64" | "linux-x86_64" | "linux-aarch64" | "macos-x86_64" | "macos-aarch64";
export interface NativeModuleContribution {
  id: string;
  protocol: "openplayer-native-v1";
  methods: string[];
  /** Windows x64; requires native.process, native.video and frames.open/status/close.
   * vapoursynth-rgb-v1 owns a filter; experimental present-rgba-v1 owns the exclusive
   * presenter and consumes post-filter CPU RGBA. No vendor-specific permission.
   */
  videoAdapter?: "vapoursynth-rgb-v1" | "present-rgba-v1";
  targets: Partial<Record<NativeTargetPlatform, { entry: string; sha256: string; args?: string[] }>>;
}
export interface NativeModuleInfo {
  id: string;
  protocol: "openplayer-native-v1";
  methods: string[];
  supported: boolean;
  running: boolean;
}
export interface NativeVideoFormat {
  width: number;
  height: number;
  frameRate: { numerator: number; denominator: number };
  pixelFormat: "rgba8" | "rgba16f";
  colorSpace: "srgb" | "linear-srgb" | "bt2020-pq";
}
export interface NativeVideoPlan {
  input: NativeVideoFormat;
  stages: Array<{
    moduleId: string;
    input: NativeVideoFormat;
    output: NativeVideoFormat;
    lookaheadFrames: number;
    maxOutputFrames: number;
  }>;
}
export interface NativeVideoAttachOptions {
  /** Presentation GPU: nonzero 16-digit hex DXGI LUID. Host 1.6.8 also matches NVIDIA hardware-copy decoding to it. */
  adapterLuid?: string;
    /** Optional SDR normalization; also supported by presentation from host 1.6.6. Not HDR passthrough. */
  inputConversion?: "none" | "sdr-bt709";
    /** Finite 1..120 source FPS cap; presentation drops only, after existing filters. Not an FG multiplier. */
  frameRateLimit?: number;
  /** Host 1.6.9+, vapoursynth-rgb-v1 only. Mutually exclusive with frameRateLimit.
   * Check native.video.autoFrameRate first. The host supplies frameRateProbe to
   * frames.open; the module returns a measured frameRateLimit in 1..120. */
  autoFrameRate?: boolean;
  settings?: Record<string, unknown>;
  /** Presentation capacity width: integer 128..3840, default 1920. */
  width?: number;
  /** Presentation capacity height: integer 128..2160, default 1080. */
  height?: number;
  /** Module-specific top-level options; host-reserved fields remain validated. */
  [option: string]: unknown;
}
export interface NativePluginApi {
  list(): Promise<NativeModuleInfo[]>;
  /** Uses installed declared permissions without repeat prompts. Native software is NOT sandboxed. */
  start(moduleId: string): Promise<void>;
  /** Sequential 64 KiB control RPC, timeout 1..5000 ms; errors terminate the session. */
  call<T = unknown>(moduleId: string, method: string, params?: unknown, options?: { timeoutMs?: number }): Promise<T>;
  stop(moduleId: string): Promise<void>;
  stopAll(): Promise<void>;
  video: {
    /** Attach the declared filter or exclusive presenter to seekable SDR media.
     * Presentation consumes post-filter CPU RGBA, requires known cadence and SDR BT.709,
     * and fits dynamic viewport frames within the opening width*height*4 byte capacity.
     * SW brightness/GPU VO options and full GPU-output color equivalence are unsupported.
     */
    attach(moduleId: string, options?: NativeVideoAttachOptions): Promise<NativeVideoStatus>;
    /** Remove the owned filter or restore saved output/decode settings and stop
     * the presentation source, then close frames; the control module may remain running.
     */
    detach(moduleId: string): Promise<NativeVideoStatus>;
    status(moduleId: string): Promise<NativeVideoStatus>;
    /** Re-filter the paused position via exact seek. Returns true when queued, false during playback.
     * Requires an active owned attachment and seekable media; does not resume playback.
     */
    refreshPaused(moduleId: string): Promise<boolean>;
    /** Validation only. Does NOT attach processing to mpv or execute any stage. */
    validatePlan(plan: NativeVideoPlan): Promise<{
      plan: NativeVideoPlan;
      output: NativeVideoFormat;
      lookaheadMs: number;
      executable: false;
    }>;
  };
}

export interface NativeVideoStatus {
  supported: boolean;
  running: boolean;
  /** Cleanup lease exists; check adapter activity and module diagnostics for actual processing. */
  attached: boolean;
  /** This module's vapoursynth-rgb-v1 filter is enabled, not the whole mpv filter list.
   * False for a present-rgba-v1 module even when a separate NR filter is upstream.
   */
  filterEnabled: boolean;
  /** This module owns an active host presentation source with an open transport.
   * Not proof of generated frames, physical output or color fidelity.
   * Absent on older hosts; inspect the native module's diagnostics for processing results.
   */
  presentationActive?: boolean;
}

export interface OpenPlayerPluginApi {
  /** Development host extension; check capabilities.has("native.process") first. */
  native: NativePluginApi;
  readonly sdkVersion: string;
  readonly api: {
    readonly compatibility: ApiCompatibility;
  };
  readonly host: HostInfo;
  readonly capabilities: HostCapabilities;
  readonly locale?: string;
  readonly theme?: Record<string, string>;
  request<T = unknown>(command: string, args?: Record<string, unknown>): Promise<T>;
  plugin: {
    getSettings<T extends PluginSettingsSnapshot = PluginSettingsSnapshot>(): Promise<T>;
  };
  log: {
    info(message: string): Promise<null>;
    warn(message: string): Promise<null>;
    error(message: string): Promise<null>;
  };
  tasks: {
    start(input: PluginTaskStartInput): Promise<PluginTaskSnapshot>;
    update(taskId: string, patch: PluginTaskUpdateInput): Promise<PluginTaskSnapshot>;
    complete(taskId: string, result?: JsonValue): Promise<PluginTaskSnapshot>;
    fail(taskId: string, error: string): Promise<PluginTaskSnapshot>;
    cancel(taskId: string): Promise<PluginTaskSnapshot>;
    markCancelled(taskId: string): Promise<PluginTaskSnapshot>;
    list(): Promise<PluginTaskSnapshot[]>;
  };
  artifacts: {
    list(args?: PluginArtifactListInput): Promise<PluginArtifactInfo[]>;
    info(path: string): Promise<PluginArtifactInfo | null>;
    remove(path: string): Promise<PluginArtifactRemoveResult>;
    clear(args?: PluginArtifactClearInput): Promise<PluginArtifactClearResult>;
  };
  onReady(handler: () => void | Promise<void>): void;
  onEvent(handler: (event: string, payload: unknown) => void): void;
  events: {
    list(): Promise<PluginRuntimeEventName[]>;
    subscribed(): PluginRuntimeEventName[];
    subscribe(event: PluginRuntimeEventName): Promise<PluginRuntimeEventName[]>;
    unsubscribe(event: PluginRuntimeEventName): Promise<PluginRuntimeEventName[]>;
  };
  onBeforeOpenMedia(
    handler: (media: PluginMediaOpenPayload) => PluginMediaOpenResult | null | Promise<PluginMediaOpenResult | null>,
  ): void;
  registerCommand(
    command: `plugin.${string}`,
    handler: (args: Record<string, JsonValue>, context: PluginRuntimeActionContext) => unknown | Promise<unknown>,
  ): void;
  commands: {
    register(
      command: `plugin.${string}`,
      handler: (args: Record<string, JsonValue>, context: PluginRuntimeActionContext) => unknown | Promise<unknown>,
    ): void;
  };
  media: {
    onBeforeOpen(
      handler: (media: PluginMediaOpenPayload) => PluginMediaOpenResult | null | Promise<PluginMediaOpenResult | null>,
    ): void;
    openStream(url: string, options?: { name?: string; loadOptions?: Record<string, string> }): Promise<{ path: string }>;
    openStreamDialog(): Promise<null>;
    current(): Promise<{ media: MediaItem | null; queue: MediaItem[]; currentIndex: number | null }>;
    currentSegment(args?: MediaSegmentInput): Promise<MediaSegment>;
    segmentTimeline(args?: MediaSegmentTimelineInput): Promise<MediaSegmentTimeline>;
    exportSegment(args: MediaSegmentExportInput): Promise<MediaSegmentExportResult>;
    snapshot(): Promise<MpvSnapshot | null>;
  };
  player: {
    play(): Promise<MpvSnapshot>;
    pause(): Promise<MpvSnapshot>;
    togglePlayback(): Promise<null>;
    stop(): Promise<null>;
    seek(args: { position?: number; delta?: number }): Promise<MpvSnapshot>;
    frameStep(): Promise<MpvSnapshot>;
    frameBackStep(): Promise<MpvSnapshot>;
    setVolume(volume: number, options?: { feedback?: boolean }): Promise<{ volume: number }>;
    setSpeed(speed: number): Promise<{ speed: number }>;
    setLoopMode(mode: LoopMode): Promise<{ loopMode: LoopMode }>;
    setVideoFill(enabled: boolean): Promise<{ videoFill: boolean }>;
    setSubtitleDelay(delay: number): Promise<{ subtitleDelay: number }>;
    selectTrack(kind: TrackKind, trackId: number | null): Promise<MpvSnapshot>;
    wall: {
      open(tiles: WallTile[]): Promise<WallTileSnapshot[]>;
      layout(tiles: WallTileLayout[]): Promise<WallTileSnapshot[]>;
      snapshot(): Promise<WallTileSnapshot[]>;
      setVisible(visible: boolean): Promise<null>;
      close(): Promise<null>;
    };
  };
  capture: {
    screenshot(args?: { format?: CaptureImageFormat; openFolder?: boolean }): Promise<unknown>;
    frame(args?: CaptureFrameInput): Promise<CaptureFrameArtifact>;
    startRecording(args?: { format?: "mkv" | "mp4" | "ts" }): Promise<unknown>;
    stopRecording(args?: { openFolder?: boolean }): Promise<unknown>;
    toggleRecording(args?: { format?: "mkv" | "mp4" | "ts"; openFolder?: boolean }): Promise<unknown>;
    recordingState(): Promise<unknown>;
  };
  audio: {
    extractClip(args?: AudioClipExtractInput): Promise<AudioClipArtifact>;
  };
  mpv: {
    getProperty<T extends MpvCorePropertyValue = MpvCorePropertyValue>(
      property: MpvCorePropertyName | string,
    ): Promise<T>;
    setProperty(property: MpvCorePropertyName | string, value: MpvCorePropertyValue): Promise<MpvSnapshot>;
    command(command: MpvCommandName | string, args?: MpvCommandArg[]): Promise<MpvSnapshot>;
    showText(text: string, options?: { durationMs?: number }): Promise<MpvSnapshot>;
    scriptMessage(...args: string[]): Promise<MpvSnapshot>;
    filters: {
      add(filterId: string, filter: MpvVideoFilterName, params?: MpvVideoFilterParams): Promise<MpvSnapshot>;
      remove(filterId: string): Promise<MpvSnapshot>;
    };
    audioFilters: {
      add(filterId: string, filter: MpvAudioFilterName, params?: MpvAudioFilterParams): Promise<MpvSnapshot>;
      remove(filterId: string): Promise<MpvSnapshot>;
    };
    setAbLoop(start: number, end: number): Promise<MpvSnapshot>;
    clearAbLoop(): Promise<MpvSnapshot>;
  };
  storage: {
    get<T extends JsonValue = JsonValue>(key: string): Promise<T | null>;
    list<T extends JsonValue = JsonValue>(args?: PluginStorageListInput): Promise<Record<string, T>>;
    info(): Promise<PluginStorageInfo>;
    markMigrated(schemaVersion?: number): Promise<PluginStorageInfo>;
    update(patch: PluginStorageUpdate): Promise<PluginStorageInfo>;
    set(key: string, value: JsonValue): Promise<null>;
    remove(key: string): Promise<boolean>;
  };
  network: {
    request(args: NetworkRequestArgs): Promise<NetworkResponse>;
    requestJson<T extends JsonValue = JsonValue>(args: NetworkJsonRequestArgs): Promise<NetworkJsonResponse<T>>;
  };
  ui: {
    toast(message: string, options?: { icon?: "info" | "camera" | "record" }): Promise<null>;
    openSettings(section?: "appearance" | "plugins" | "playback" | "shortcuts" | "about"): Promise<null>;
    openPanel(panel: "playlist" | "tracks" | "speed" | "loop"): Promise<null>;
    openView(viewId: string): Promise<null>;
    closeView(): Promise<null>;
  };
  playlist: {
    current(): Promise<{ media: MediaItem | null; queue: MediaItem[]; currentIndex: number | null }>;
    playIndex(index: number): Promise<null>;
    clear(): Promise<null>;
    openMediaFiles(): Promise<{ paths: string[] }>;
    appendMediaFiles(): Promise<{ paths: string[] }>;
  };
  filesystem: {
    pickMedia(options?: { multiple?: boolean }): Promise<string[]>;
    pickDirectory(): Promise<string | null>;
    revealPath(path: string): Promise<null>;
    openDirectory(path: string): Promise<null>;
  };
  subtitle: {
    pickExternal(): Promise<MpvSnapshot | null>;
    currentCue(): Promise<CurrentSubtitleCue | null>;
    setStyle(style: SubtitleStylePatch): Promise<MpvSnapshot>;
    documents: {
      create(args: SubtitleDocumentWriteInput): Promise<SubtitleDocumentResult>;
      list(): Promise<SubtitleDocumentTrack[]>;
      read(trackId: number): Promise<SubtitleDocumentReadResult>;
      remove(trackId: number): Promise<MpvSnapshot>;
      replace(trackId: number, args: SubtitleDocumentWriteInput): Promise<SubtitleDocumentResult>;
      appendCues(trackId: number, args: SubtitleDocumentAppendInput): Promise<SubtitleDocumentResult>;
    };
    loadGenerated(args: GeneratedSubtitleInput): Promise<GeneratedSubtitleResult>;
    loadGeneratedCues(args: GeneratedSubtitleCuesInput): Promise<GeneratedSubtitleResult>;
    listGenerated(): Promise<GeneratedSubtitleTrack[]>;
    readGenerated(trackId: number): Promise<GeneratedSubtitleReadResult>;
    removeGenerated(trackId: number): Promise<MpvSnapshot>;
    replaceGenerated(trackId: number, args: GeneratedSubtitleInput): Promise<GeneratedSubtitleResult>;
    replaceGeneratedCues(trackId: number, args: GeneratedSubtitleCuesInput): Promise<GeneratedSubtitleResult>;
    appendGeneratedCues(trackId: number, args: AppendGeneratedSubtitleCuesInput): Promise<GeneratedSubtitleResult>;
    setDelay(delay: number): Promise<{ subtitleDelay: number }>;
    selectTrack(trackId: number | null): Promise<MpvSnapshot>;
  };
}

export function defineOpenPlayerPlugin(setup: (api: OpenPlayerPluginApi) => void | Promise<void>): void;

declare global {
  const openplayer: OpenPlayerPluginApi;
}
