import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";
import { validateManifest } from "../scripts/validate-manifest.mjs";

function readJson(path) {
  return JSON.parse(readFileSync(resolve(path), "utf8"));
}

test("official plugin repository publishes the 1.6.0 SDK generation", () => {
  assert.equal(readJson("package.json").version, "1.6.0");
  assert.equal(readJson("packages/sdk/package.json").version, "1.6.0");
});

test("runtime examples and new wall SDK features require OpenPlayer 1.6.0", () => {
  const manifests = [
    "plugins/capture-tools/manifest.json",
    "plugins/iptv-channel-switcher/manifest.json",
    "plugins/multi-stream-wall/manifest.json",
    "plugins/network-stream/manifest.json",
    "plugins/segment-export/manifest.json",
    "plugins/subtitle-typography/manifest.json",
    "templates/runtime-plugin/manifest.json",
  ].map(readJson);

  for (const manifest of manifests) {
    assert.equal(manifest.version, "1.6.0", `${manifest.id} should publish the 1.6.0 package generation`);
    assert.equal(manifest.minHostVersion, "1.6.0", `${manifest.id} should target the 1.6.0 host contract`);
  }
});

test("official plugin READMEs reference 1.6.0 package artifacts", () => {
  const readmes = [
    ["plugins/capture-tools/README.md", "CaptureTools_1.6.0.opplugin"],
    ["plugins/iptv-channel-switcher/README.md", "IPTVChannelSwitcher_1.6.0.opplugin"],
    ["plugins/network-stream/README.md", "NetworkStream_1.6.0.opplugin"],
    ["plugins/segment-export/README.md", "SegmentExport_1.6.0.opplugin"],
    ["plugins/subtitle-typography/README.md", "SubtitleTypography_1.6.0.opplugin"],
  ];

  for (const [readmePath, packageName] of readmes) {
    const readme = readFileSync(resolve(readmePath), "utf8");
    assert.match(readme, new RegExp(packageName.replaceAll(".", "\\.")), `${readmePath} should document ${packageName}`);
  }
});

test("SDK exposes permissioned mpv core controls", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");

  assert.match(sdk, /"mpv\.core"/, "SDK should type the mpv.core permission");
  assert.match(sdk, /"mpv\.filters"/, "SDK should type the mpv.filters permission");
  assert.match(sdk, /"mpv\.osd"/, "SDK should type the mpv.osd permission");
  assert.match(sdk, /"mpv\.scriptMessage"/, "SDK should type the mpv.scriptMessage permission");
  assert.match(sdk, /mpv:\s*\{[\s\S]*setProperty/, "SDK should expose openplayer.mpv.setProperty");
  assert.match(sdk, /mpv:\s*\{[\s\S]*filters:\s*\{[\s\S]*add/, "SDK should expose plugin-scoped mpv filters");
  assert.match(sdk, /audioFilters:\s*\{[\s\S]*add/, "SDK should expose plugin-scoped mpv audio filters");
  assert.match(sdk, /setAbLoop/, "SDK should expose AB loop controls");
});

test("official manifest validation accepts host-supported runtime permissions", () => {
  const manifest = {
    id: "dev.openplayer.test.mpv-control",
    name: "MPV Control Test",
    version: "1.6.0",
    apiVersion: "1",
    entry: "manifest",
    runtime: {
      kind: "manifest",
    },
    contributes: {
      capabilities: [
        {
          id: "mpv-control",
          name: "MPV Control",
          kind: "mpvControl",
          permissions: ["mpv.core", "mpv.filters", "mpv.osd", "mpv.scriptMessage"],
        },
        {
          id: "segment-export",
          name: "Segment Export",
          kind: "audioTool",
          permissions: ["media.export"],
        },
      ],
    },
  };

  assert.doesNotThrow(() => validateManifest(manifest, manifest.id));
});

test("official manifest validation rejects host-unsupported runtime and placements", () => {
  const wasmRuntime = {
    id: "dev.openplayer.test.wasm",
    name: "WASM Test",
    version: "1.6.0",
    apiVersion: "1",
    entry: "manifest",
    runtime: {
      kind: "wasm",
    },
    contributes: {
      capabilities: [
        {
          id: "capture",
          name: "Capture",
          kind: "capture",
          permissions: ["mpv.capture"],
        },
      ],
    },
  };
  const unsupportedSettingPlacement = {
    id: "dev.openplayer.test.setting-placement",
    name: "Setting Placement Test",
    version: "1.6.0",
    apiVersion: "1",
    entry: "manifest",
    runtime: {
      kind: "manifest",
    },
    contributes: {
      settings: [
        {
          id: "inline",
          label: "Inline",
          kind: "boolean",
          placement: "settings",
          defaultValue: true,
        },
      ],
    },
  };
  const unsupportedActionPlacement = {
    id: "dev.openplayer.test.action-placement",
    name: "Action Placement Test",
    version: "1.6.0",
    apiVersion: "1",
    entry: "manifest",
    runtime: {
      kind: "manifest",
    },
    contributes: {
      actions: [
        {
          id: "settings-action",
          label: "Settings",
          placement: "settings",
          command: "app.openSettings",
          icon: "settings",
        },
      ],
    },
  };

  assert.throws(() => validateManifest(wasmRuntime, wasmRuntime.id), /unsupported runtime kind wasm/);
  assert.throws(
    () => validateManifest(unsupportedSettingPlacement, unsupportedSettingPlacement.id),
    /unsupported setting placement settings/,
  );
  assert.throws(
    () => validateManifest(unsupportedActionPlacement, unsupportedActionPlacement.id),
    /unsupported action placement settings/,
  );
});

test("SDK exposes API metadata and runtime event subscriptions", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.match(sdk, /ApiCompatibility/, "SDK should type API compatibility metadata");
  assert.match(sdk, /"plugin\.settings"/, "SDK should type plugin settings host capability");
  assert.match(sdk, /plugin:\s*\{[\s\S]*getSettings/, "SDK should expose openplayer.plugin.getSettings");
  assert.match(sdk, /PluginRuntimeEventName/, "SDK should type runtime event names");
  assert.match(sdk, /events:\s*\{[\s\S]*subscribe/, "SDK should expose openplayer.events.subscribe");
  assert.match(sdk, /events:\s*\{[\s\S]*unsubscribe/, "SDK should expose openplayer.events.unsubscribe");
  assert.match(sdk, /"playlist\.changed"/, "SDK should type playlist changed events");
  assert.match(sdk, /"recording\.changed"/, "SDK should type recording changed events");
  assert.match(sdk, /log:\s*\{[\s\S]*info\(message: string\): Promise<null>/, "SDK should expose plugin log info");
  assert.match(sdk, /warn\(message: string\): Promise<null>/, "SDK should expose plugin log warning");
  assert.match(sdk, /error\(message: string\): Promise<null>/, "SDK should expose plugin log error");
  assert.match(readme, /playlist\.changed[\s\S]*recording\.changed/, "SDK README should document queue and recording change events");
  assert.match(readme, /openplayer\.log\.info[\s\S]*plugin runtime log panel/, "SDK README should document host-visible plugin logs");
});

test("official manifest validation mirrors host runtime event allowlist", () => {
  const manifest = {
    id: "dev.openplayer.test.events",
    name: "Runtime Events Test",
    version: "1.6.0",
    apiVersion: "1",
    entry: "manifest",
    runtime: {
      kind: "webviewJs",
      entry: "runtime/plugin.js",
      sandbox: "openplayer-worker",
      events: ["playlist.changed", "recording.changed"],
    },
    contributes: {
      capabilities: [
        {
          id: "events",
          name: "Events",
          kind: "mpvControl",
        },
      ],
    },
  };

  assert.doesNotThrow(() => validateManifest(manifest, manifest.id));
  assert.throws(
    () =>
      validateManifest(
        {
          ...manifest,
          runtime: { ...manifest.runtime, events: ["playlist.changed", "unsafe.event"] },
        },
        manifest.id,
      ),
    /unsupported runtime event unsafe\.event/,
  );
});

test("SDK exposes host-managed plugin task lifecycle primitives", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.match(sdk, /"plugin\.tasks"/, "SDK should type the plugin.tasks host capability");
  assert.match(sdk, /type PluginTaskStatus/, "SDK should type plugin task statuses");
  assert.match(sdk, /interface PluginTaskStartInput/, "SDK should type task start input");
  assert.match(sdk, /interface PluginTaskSnapshot/, "SDK should type task snapshots");
  assert.match(sdk, /tasks:\s*\{[\s\S]*start\(input: PluginTaskStartInput\)/, "SDK should expose openplayer.tasks.start");
  assert.match(sdk, /tasks:\s*\{[\s\S]*update\(taskId: string, patch: PluginTaskUpdateInput\)/, "SDK should expose openplayer.tasks.update");
  assert.match(sdk, /tasks:\s*\{[\s\S]*cancel\(taskId: string\)/, "SDK should expose openplayer.tasks.cancel");
  assert.match(sdk, /markCancelled\(taskId: string\)/, "SDK should expose cancellation acknowledgement");
  assert.match(readme, /openplayer\.tasks[\s\S]*transcription[\s\S]*cancel/, "SDK README should document tasks as a generic transcription-friendly lifecycle primitive");
});

test("SDK exposes generic generated subtitle composition primitives", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const validator = readFileSync(resolve("scripts/validate-manifest.mjs"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.match(sdk, /"subtitle\.generated"/, "SDK should type the generated subtitle host capability");
  assert.match(sdk, /"subtitle\.cues"/, "SDK should type the structured subtitle cue host capability");
  assert.match(sdk, /"subtitle\.style"/, "SDK should type the high-level subtitle style host capability");
  assert.match(sdk, /"subtitle\.documents"/, "SDK should type the unified subtitle document host capability");
  assert.match(sdk, /"subtitle\.write"/, "SDK should type the subtitle.write permission");
  assert.match(sdk, /interface SubtitleStylePatch/, "SDK should type high-level subtitle style patches");
  assert.match(sdk, /type SubtitleDocumentWriteInput/, "SDK should type unified subtitle document writes");
  assert.match(sdk, /interface SubtitleDocumentAppendInput/, "SDK should type unified subtitle document appends");
  assert.match(sdk, /type SubtitleDocumentResult = GeneratedSubtitleResult/, "SDK should alias subtitle document results to generated subtitle results");
  assert.match(sdk, /documents:\s*\{[\s\S]*create\(args: SubtitleDocumentWriteInput\): Promise<SubtitleDocumentResult>/, "SDK should expose subtitle document creation");
  assert.match(sdk, /documents:\s*\{[\s\S]*appendCues\(trackId: number, args: SubtitleDocumentAppendInput\): Promise<SubtitleDocumentResult>/, "SDK should expose subtitle document cue append");
  assert.match(sdk, /documents:\s*\{[\s\S]*remove\(trackId: number\): Promise<MpvSnapshot>/, "SDK should expose subtitle document removal");
  assert.match(sdk, /loadGenerated\(args: GeneratedSubtitleInput\)/, "SDK should expose openplayer.subtitle.loadGenerated");
  assert.match(sdk, /interface SubtitleCue/, "SDK should type structured subtitle cues");
  assert.match(sdk, /interface GeneratedSubtitleCuesInput/, "SDK should type generated subtitle cue input");
  assert.match(sdk, /interface AppendGeneratedSubtitleCuesInput/, "SDK should type generated subtitle cue append input");
  assert.match(sdk, /loadGeneratedCues\(args: GeneratedSubtitleCuesInput\)/, "SDK should expose structured cue subtitle loading");
  assert.match(sdk, /interface GeneratedSubtitleTrack/, "SDK should type plugin-owned generated subtitle tracks");
  assert.match(sdk, /interface GeneratedSubtitleReadResult/, "SDK should type generated subtitle readback results");
  assert.match(sdk, /listGenerated\(\): Promise<GeneratedSubtitleTrack\[\]>/, "SDK should expose generated subtitle listing");
  assert.match(sdk, /readGenerated\(trackId: number\): Promise<GeneratedSubtitleReadResult>/, "SDK should expose generated subtitle readback");
  assert.match(sdk, /removeGenerated\(trackId: number\): Promise<MpvSnapshot>/, "SDK should expose generated subtitle removal");
  assert.match(sdk, /replaceGenerated\(trackId: number, args: GeneratedSubtitleInput\)/, "SDK should expose generated subtitle replacement");
  assert.match(sdk, /replaceGeneratedCues\(trackId: number, args: GeneratedSubtitleCuesInput\)/, "SDK should expose structured cue subtitle replacement");
  assert.match(sdk, /appendGeneratedCues\(trackId: number, args: AppendGeneratedSubtitleCuesInput\)/, "SDK should expose structured cue subtitle append");
  assert.match(sdk, /setStyle\(style: SubtitleStylePatch\): Promise<MpvSnapshot>/, "SDK should expose openplayer.subtitle.setStyle");
  assert.match(validator, /"subtitle\.write"/, "manifest validation should allow subtitle.write as a resource permission");
  assert.match(readme, /network\.request[\s\S]*subtitle\.documents\.create/, "SDK README should document AI-like subtitle plugins as network plus subtitle document composition");
  assert.match(readme, /subtitle\.setStyle[\s\S]*mpv\.subtitleStyle/, "SDK README should document subtitle style updates as part of the subtitle API");
  assert.match(readme, /openplayer\.subtitle\.documents[\s\S]*creation[\s\S]*readback[\s\S]*replacement[\s\S]*append[\s\S]*removal/, "SDK README should document unified subtitle document lifecycle management");
  assert.match(readme, /SubtitleCue\[\][\s\S]*subtitle\.documents\.create/, "SDK README should document structured cue subtitle generation through documents");
  assert.match(readme, /real-time transcription[\s\S]*subtitle\.documents\.appendCues/, "SDK README should document incremental cue append for real-time transcription");
  assert.match(readme, /loadGeneratedCues[\s\S]*appendGeneratedCues[\s\S]*compatibility aliases/, "SDK README should keep old generated subtitle helpers as compatibility aliases");
});

test("SDK exposes generic current subtitle read primitives", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const validator = readFileSync(resolve("scripts/validate-manifest.mjs"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.match(sdk, /"subtitle\.read"/, "SDK should type the subtitle.read permission");
  assert.match(sdk, /interface CurrentSubtitleCue/, "SDK should type current subtitle cue snapshots");
  assert.match(sdk, /currentCue\(\): Promise<CurrentSubtitleCue \| null>/, "SDK should expose openplayer.subtitle.currentCue");
  assert.match(validator, /"subtitle\.read"/, "manifest validation should allow subtitle.read as a resource permission");
  assert.match(readme, /subtitle\.currentCue[\s\S]*network\.request[\s\S]*subtitle\.documents\.create/, "SDK README should document translation as subtitle read, network, and subtitle document composition");
});

test("SDK exposes generic audio clip extraction primitives", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const validator = readFileSync(resolve("scripts/validate-manifest.mjs"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.match(sdk, /"audio\.extractClip"/, "SDK should type the audio clip extraction host capability");
  assert.match(sdk, /"audio\.extract"/, "SDK should type the audio.extract permission");
  assert.match(sdk, /extractClip\(args\?: AudioClipExtractInput\)/, "SDK should expose openplayer.audio.extractClip");
  assert.match(validator, /"audio\.extract"/, "manifest validation should allow audio.extract as a resource permission");
  assert.match(readme, /audio\.extractClip[\s\S]*network\.request[\s\S]*subtitle\.documents\.create/, "SDK README should document AI transcription as audio, network, and subtitle document composition");
});

test("SDK exposes generic frame capture artifact primitives", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.match(sdk, /"capture\.frame"/, "SDK should type the capture.frame host capability");
  assert.match(sdk, /interface CaptureFrameInput/, "SDK should type frame capture input");
  assert.match(sdk, /interface CaptureFrameArtifact/, "SDK should type managed frame capture artifacts");
  assert.match(sdk, /frame\(args\?: CaptureFrameInput\): Promise<CaptureFrameArtifact>/, "SDK should expose openplayer.capture.frame");
  assert.match(readme, /capture\.frame[\s\S]*network\.request[\s\S]*bodyFile/, "SDK README should document frame artifacts as network-uploadable inputs");
});

test("SDK exposes managed artifact lifecycle primitives", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.match(sdk, /"plugin\.artifacts"/, "SDK should type the plugin.artifacts host capability");
  assert.match(sdk, /type PluginArtifactKind = "audioClip" \| "frameCapture"/, "SDK should type artifact kinds");
  assert.match(sdk, /interface PluginArtifactInfo/, "SDK should type plugin artifact metadata");
  assert.match(sdk, /list\(args\?: PluginArtifactListInput\): Promise<PluginArtifactInfo\[]>/, "SDK should expose artifact listing");
  assert.match(sdk, /remove\(path: string\): Promise<PluginArtifactRemoveResult>/, "SDK should expose artifact removal");
  assert.match(sdk, /clear\(args\?: PluginArtifactClearInput\): Promise<PluginArtifactClearResult>/, "SDK should expose artifact cleanup");
  assert.match(readme, /openplayer\.artifacts[\s\S]*list[\s\S]*remove[\s\S]*clear/, "SDK README should document artifact lifecycle helpers");
  assert.match(readme, /audio\.extract[\s\S]*mpv\.capture/, "SDK README should document artifact permission gating");
});

test("SDK documents theme-aware plugin UI component classes", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.match(sdk, /type PluginUiClassName/, "SDK should type standardized plugin UI class names");
  assert.match(sdk, /"op-button"/, "SDK should include the standard button class");
  assert.match(sdk, /"op-input"/, "SDK should include the standard input class");
  assert.match(sdk, /"op-list-item"/, "SDK should include the standard list item class");
  assert.match(sdk, /"op-toolbar"/, "SDK should include the standard toolbar class");
  assert.match(sdk, /"op-field"/, "SDK should include the standard field class");
  assert.match(sdk, /"op-tab"/, "SDK should include the standard tab class");
  assert.match(sdk, /"op-empty"/, "SDK should include the standard empty-state class");
  assert.match(sdk, /"op-button--danger"/, "SDK should include the standard danger button variant");
  assert.match(sdk, /"op-switch"/, "SDK should include the standard switch class");
  assert.match(sdk, /"op-slider"/, "SDK should include the standard slider class");
  assert.match(sdk, /"op-table"/, "SDK should include the standard table class");
  assert.match(sdk, /"op-kbd"/, "SDK should include the standard keyboard hint class");
  assert.match(readme, /\.op-button[\s\S]*--op-accent/, "SDK README should document theme-aware standard plugin controls");
  assert.match(readme, /\.op-toolbar[\s\S]*\.op-field[\s\S]*\.op-tabs[\s\S]*\.op-empty/, "SDK README should document reusable plugin UI layout and state classes");
  assert.match(readme, /\.op-switch[\s\S]*\.op-slider[\s\S]*\.op-table[\s\S]*\.op-kbd/, "SDK README should document interactive and dense-data plugin UI classes");
});

test("SDK exposes plugin storage schema metadata for upgrade-aware plugins", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");
  const validator = readFileSync(resolve("scripts/validate-manifest.mjs"), "utf8");

  assert.match(sdk, /interface PluginStorageInfo/, "SDK should type plugin storage schema metadata");
  assert.match(sdk, /totalBytes: number/, "SDK should type plugin storage byte usage");
  assert.match(sdk, /maxValueBytes: number/, "SDK should type plugin storage value limits");
  assert.match(sdk, /interface PluginStorageListInput/, "SDK should type filtered plugin storage listing");
  assert.match(sdk, /interface PluginStorageUpdate/, "SDK should type atomic storage batch updates");
  assert.match(sdk, /list<T extends JsonValue = JsonValue>\(args\?: PluginStorageListInput\)/, "SDK should expose filtered openplayer.storage.list");
  assert.match(sdk, /info\(\): Promise<PluginStorageInfo>/, "SDK should expose openplayer.storage.info");
  assert.match(sdk, /markMigrated\(schemaVersion\?: number\): Promise<PluginStorageInfo>/, "SDK should expose storage migration acknowledgement");
  assert.match(sdk, /update\(patch: PluginStorageUpdate\): Promise<PluginStorageInfo>/, "SDK should expose atomic storage batch updates");
  assert.match(sdk, /interface PluginStorageContribution/, "SDK should type manifest storage contributions");
  assert.match(validator, /validateStorageContribution/, "official manifest validation should validate contributes.storage");
  assert.match(readme, /contributes\.storage[\s\S]*defaults[\s\S]*upgrade[\s\S]*storage\.info/, "SDK README should document storage defaults and upgrade-aware migrations");
  assert.match(readme, /storage\.list\(\{ prefix[\s\S]*totalBytes[\s\S]*maxValueBytes/, "SDK README should document filtered storage scans and quota metadata");
  assert.match(readme, /storage\.update[\s\S]*set[\s\S]*remove/, "SDK README should document atomic storage batch updates");
});

test("runtime plugin template uses its manifest-declared storage defaults", () => {
  const manifest = readJson("templates/runtime-plugin/manifest.json");
  const runtime = readFileSync(resolve("templates/runtime-plugin/runtime/plugin.js"), "utf8");
  const defaultKeys = Object.keys(manifest.contributes.storage.defaults).sort();
  const runtimeKeys = [
    ...new Set([...runtime.matchAll(/openplayer\.storage\.(?:get|set)\("([^"]+)"/g)].map((match) => match[1])),
  ].sort();

  assert.deepEqual(runtimeKeys, defaultKeys);
});

test("official manifest validation mirrors host storage default limits", () => {
  const manifest = {
    id: "dev.openplayer.test.too-many-storage-defaults",
    name: "Too Many Storage Defaults",
    version: "1.6.0",
    apiVersion: "1",
    entry: "manifest",
    runtime: {
      kind: "manifest",
    },
    contributes: {
      storage: {
        version: 1,
        defaults: Object.fromEntries(Array.from({ length: 257 }, (_, index) => [`key.${index}`, index])),
      },
    },
  };

  assert.throws(() => validateManifest(manifest, manifest.id), /storage defaults define too many keys/);
});

test("SDK exposes generic current media segment primitives", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.match(sdk, /"media\.segments"/, "SDK should type the media.segments host capability");
  assert.match(sdk, /interface MediaSegmentInput/, "SDK should type current media segment input");
  assert.match(sdk, /interface MediaSegment/, "SDK should type normalized current media segments");
  assert.match(sdk, /interface MediaSegmentTimelineInput/, "SDK should type media timeline segmentation input");
  assert.match(sdk, /interface MediaSegmentTimeline/, "SDK should type media timeline segmentation output");
  assert.match(sdk, /currentSegment\(args\?: MediaSegmentInput\): Promise<MediaSegment>/, "SDK should expose openplayer.media.currentSegment");
  assert.match(sdk, /segmentTimeline\(args\?: MediaSegmentTimelineInput\): Promise<MediaSegmentTimeline>/, "SDK should expose openplayer.media.segmentTimeline");
  assert.match(readme, /media\.currentSegment[\s\S]*audio\.extractClip/, "SDK README should document current media segments as an audio extraction helper");
  assert.match(readme, /segmentTimeline[\s\S]*batch transcription/, "SDK README should document segment timelines for batch transcription");
});

test("SDK exposes host-mediated media segment export primitives", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const validator = readFileSync(resolve("scripts/validate-manifest.mjs"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.match(sdk, /"media\.segmentExport"/, "SDK should type media segment export as a host capability");
  assert.match(sdk, /"media\.export"/, "SDK should type the media.export permission");
  assert.match(sdk, /type MediaSegmentExportKind = "audio" \| "video"/, "SDK should type audio and video segment export kinds");
  assert.match(sdk, /type AudioSegmentExportFormat = "wav" \| "mp3" \| "m4a" \| "flac"/, "SDK should type audio export formats");
  assert.match(sdk, /type VideoSegmentExportFormat = "mp4" \| "mkv"/, "SDK should type video export formats");
  assert.match(sdk, /interface MediaSegmentExportInput/, "SDK should type segment export input");
  assert.match(sdk, /interface MediaSegmentExportResult/, "SDK should type segment export results");
  assert.match(sdk, /exportSegment\(args: MediaSegmentExportInput\): Promise<MediaSegmentExportResult>/, "SDK should expose openplayer.media.exportSegment");
  assert.match(validator, /"media\.export"/, "official manifest validation should allow media.export as a resource permission");
  assert.match(readme, /media\.exportSegment[\s\S]*Downloads[\s\S]*mp3[\s\S]*mp4/, "SDK README should document host-mediated audio and video segment export");
});

test("SDK does not expose provider-specific AI permissions", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const validator = readFileSync(resolve("scripts/validate-manifest.mjs"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.doesNotMatch(sdk, /"ai\.transcribe"|"ai\.translate"/, "SDK should not type AI-specific permissions without a real host AI API");
  assert.doesNotMatch(validator, /"ai\.transcribe"|"ai\.translate"/, "manifest validation should reject reserved AI-specific permissions");
  assert.doesNotMatch(readme, /`ai\.transcribe`|`ai\.translate`/, "SDK README should not tell plugin authors to request reserved AI permissions");
});

test("official manifest validation rejects provider-specific AI capability kinds", () => {
  const manifest = {
    id: "dev.example.ai-plugin",
    name: "Example AI Plugin",
    version: "1.6.0",
    entry: "manifest",
    contributes: {
      capabilities: [
        {
          id: "ai-transcription",
          name: "AI Transcription",
          kind: "aiTranscription",
        },
      ],
    },
  };

  assert.throws(() => validateManifest(manifest, manifest.id), /unsupported capability kind/);
});

test("SDK exposes managed artifact uploads for network requests", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");
  const readme = readFileSync(resolve("packages/sdk/README.md"), "utf8");

  assert.match(sdk, /interface NetworkRequestBodyFile/, "SDK should type host-managed network body files");
  assert.match(sdk, /bodyFile\?: NetworkRequestBodyFile/, "network.request should accept bodyFile");
  assert.match(sdk, /"network\.json"/, "SDK should type the JSON network helper capability");
  assert.match(sdk, /interface NetworkJsonRequestArgs/, "SDK should type JSON network request args");
  assert.match(sdk, /interface NetworkJsonResponse/, "SDK should type JSON network responses");
  assert.match(sdk, /requestJson<T extends JsonValue = JsonValue>\(args: NetworkJsonRequestArgs\): Promise<NetworkJsonResponse<T>>/, "SDK should expose openplayer.network.requestJson");
  assert.match(readme, /bodyFile[\s\S]*audio\.extractClip/, "SDK README should document artifact upload from extracted audio clips");
  assert.match(
    readme,
    /requestJson[\s\S]*provider-backed JSON APIs/,
    "SDK README should document requestJson for provider-backed JSON APIs",
  );
});

test("SDK validation and docs expose the tv action icon", () => {
  const validator = readFileSync(resolve("scripts/validate-manifest.mjs"), "utf8");
  const readme = readFileSync(resolve("README.md"), "utf8");
  const readmeZh = readFileSync(resolve("README.zh-CN.md"), "utf8");

  assert.match(validator, /supportedActionIcons[\s\S]*"tv"/, "official manifest validation should allow the tv action icon");
  assert.match(readme, /`tv`/, "English README should document the tv action icon for TV-like plugins");
  assert.match(readmeZh, /`tv`/, "Chinese README should document the tv action icon for TV-like plugins");
});

test("manifest validation supports setting-backed side panel opacity", () => {
  const validator = readFileSync(resolve("scripts/validate-manifest.mjs"), "utf8");
  const manifest = readJson("plugins/iptv-channel-switcher/manifest.json");

  assert.match(validator, /frameOpacitySetting[\s\S]*number setting/, "official manifest validation should require numeric frame opacity settings");
  assert.equal(manifest.contributes.views[0].frameOpacitySetting, "panel-opacity");
  assert.equal(manifest.contributes.settings.find((setting) => setting.id === "panel-opacity").kind, "number");
});

test("network stream runtime uses 1.6.0 host capability metadata before opening streams", () => {
  const runtime = readFileSync(resolve("plugins/network-stream/runtime/plugin.js"), "utf8");

  assert.match(runtime, /openplayer\.api\.compatibility/, "network stream should read SDK compatibility metadata");
  assert.match(runtime, /capabilities\.has\("media\.openStream"\)/, "network stream should guard stream UI by host capability");
});
