import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";

function readJson(path) {
  return JSON.parse(readFileSync(resolve(path), "utf8"));
}

test("official plugin repository publishes the 1.5.1 SDK generation", () => {
  assert.equal(readJson("package.json").version, "1.5.1");
  assert.equal(readJson("packages/sdk/package.json").version, "1.5.1");
});

test("runtime examples and new wall SDK features require OpenPlayer 1.5.1", () => {
  const manifests = [
    "plugins/capture-tools/manifest.json",
    "plugins/iptv-channel-switcher/manifest.json",
    "plugins/multi-stream-wall/manifest.json",
    "plugins/network-stream/manifest.json",
    "plugins/subtitle-typography/manifest.json",
    "templates/runtime-plugin/manifest.json",
  ].map(readJson);

  for (const manifest of manifests) {
    assert.equal(manifest.version, "1.5.1", `${manifest.id} should publish the 1.5.1 package generation`);
    assert.equal(manifest.minHostVersion, "1.5.1", `${manifest.id} should target the 1.5.1 host contract`);
  }
});

test("official plugin READMEs reference 1.5.1 package artifacts", () => {
  const readmes = [
    ["plugins/capture-tools/README.md", "CaptureTools_1.5.1.opplugin"],
    ["plugins/iptv-channel-switcher/README.md", "IPTVChannelSwitcher_1.5.1.opplugin"],
    ["plugins/network-stream/README.md", "NetworkStream_1.5.1.opplugin"],
    ["plugins/subtitle-typography/README.md", "SubtitleTypography_1.5.1.opplugin"],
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

test("SDK exposes API metadata and runtime event subscriptions", () => {
  const sdk = readFileSync(resolve("packages/sdk/index.d.ts"), "utf8");

  assert.match(sdk, /ApiCompatibility/, "SDK should type API compatibility metadata");
  assert.match(sdk, /"plugin\.settings"/, "SDK should type plugin settings host capability");
  assert.match(sdk, /plugin:\s*\{[\s\S]*getSettings/, "SDK should expose openplayer.plugin.getSettings");
  assert.match(sdk, /PluginRuntimeEventName/, "SDK should type runtime event names");
  assert.match(sdk, /events:\s*\{[\s\S]*subscribe/, "SDK should expose openplayer.events.subscribe");
  assert.match(sdk, /events:\s*\{[\s\S]*unsubscribe/, "SDK should expose openplayer.events.unsubscribe");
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

test("network stream runtime uses 1.5.1 host capability metadata before opening streams", () => {
  const runtime = readFileSync(resolve("plugins/network-stream/runtime/plugin.js"), "utf8");

  assert.match(runtime, /openplayer\.api\.compatibility/, "network stream should read SDK compatibility metadata");
  assert.match(runtime, /capabilities\.has\("media\.openStream"\)/, "network stream should guard stream UI by host capability");
});
