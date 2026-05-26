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
}

export interface NetworkResponse {
  url: string;
  status: number;
  ok: boolean;
  headers: Record<string, string>;
  text: string;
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
  message: string | null;
}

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

export interface OpenPlayerPluginApi {
  readonly sdkVersion: string;
  readonly locale?: string;
  readonly theme?: Record<string, string>;
  request<T = unknown>(command: string, args?: Record<string, unknown>): Promise<T>;
  onReady(handler: () => void | Promise<void>): void;
  onEvent(handler: (event: string, payload: unknown) => void): void;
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
