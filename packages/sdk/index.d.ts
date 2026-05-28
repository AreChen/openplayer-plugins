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
  timeoutMs?: number;
  responseType?: "text" | "base64";
}

export interface NetworkResponse {
  url: string;
  status: number;
  ok: boolean;
  headers: Record<string, string>;
  text: string;
  bodyBase64?: string;
}

export interface HostInfo {
  name: "OpenPlayer";
  version: string;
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
  | "plugin.storage"
  | "plugin.views"
  | "player.playback"
  | "player.tracks"
  | "player.snapshot"
  | "playlist.read"
  | "playlist.write"
  | "media.openStream"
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
  | "filesystem.pick"
  | "filesystem.reveal"
  | "subtitle.external"
  | "ui.toast"
  | "ui.panels"
  | "ui.permissionRisk"
  | "ui.settings";

export type PluginPermission =
  | "mpv.subtitleStyle"
  | "mpv.loadOptions"
  | "mpv.capture"
  | "mpv.wall"
  | "mpv.core"
  | "mpv.filters"
  | "mpv.osd"
  | "mpv.scriptMessage"
  | "media.openStream"
  | "filesystem.pick"
  | "filesystem.reveal"
  | "network.request"
  | "ai.transcribe"
  | "ai.translate";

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

export interface OpenPlayerPluginApi {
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
    screenshot(args?: { format?: "png" | "jpg" | "webp"; openFolder?: boolean }): Promise<unknown>;
    startRecording(args?: { format?: "mkv" | "mp4" | "ts" }): Promise<unknown>;
    stopRecording(args?: { openFolder?: boolean }): Promise<unknown>;
    toggleRecording(args?: { format?: "mkv" | "mp4" | "ts"; openFolder?: boolean }): Promise<unknown>;
    recordingState(): Promise<unknown>;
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
    list<T extends JsonValue = JsonValue>(): Promise<Record<string, T>>;
    set(key: string, value: JsonValue): Promise<null>;
    remove(key: string): Promise<boolean>;
  };
  network: {
    request(args: NetworkRequestArgs): Promise<NetworkResponse>;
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
    setDelay(delay: number): Promise<{ subtitleDelay: number }>;
    selectTrack(trackId: number | null): Promise<MpvSnapshot>;
  };
}

export function defineOpenPlayerPlugin(setup: (api: OpenPlayerPluginApi) => void | Promise<void>): void;

declare global {
  const openplayer: OpenPlayerPluginApi;
}
