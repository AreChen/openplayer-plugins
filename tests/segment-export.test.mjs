import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";

function readJson(path) {
  return JSON.parse(readFileSync(resolve(path), "utf8"));
}

function readText(path) {
  return readFileSync(resolve(path), "utf8");
}

test("segment export plugin exposes a user-facing audio and video export panel", () => {
  const manifest = readJson("plugins/segment-export/manifest.json");
  const runtime = readText("plugins/segment-export/runtime/plugin.js");
  const view = readText("plugins/segment-export/view/index.html");

  assert.equal(manifest.id, "dev.openplayer.segment.export");
  assert.equal(manifest.version, "1.6.0");
  assert.equal(manifest.minHostVersion, "1.6.0");
  assert.equal(manifest.runtime.kind, "webviewJs");

  const capability = manifest.contributes.capabilities.find((item) => item.id === "segment-export");
  assert.equal(capability.kind, "audioTool");
  assert.deepEqual(capability.permissions, ["media.export"]);

  assert.equal(manifest.contributes.actions.length, 2);
  assert.deepEqual(
    manifest.contributes.actions.map((action) => action.placement).sort(),
    ["contextMenu", "controls.right"],
  );
  assert.ok(manifest.contributes.actions.every((action) => action.command === "plugin.open-segment-export"));
  assert.ok(manifest.contributes.actions.every((action) => action.requiresMedia === true));

  const viewContribution = manifest.contributes.views.find((item) => item.id === "export");
  assert.equal(viewContribution.presentation, "sidePanel");
  assert.equal(viewContribution.entry, "view/index.html");

  assert.match(runtime, /capabilities\.has\("media\.segmentExport"\)/);
  assert.match(runtime, /capabilities\.hasPermission\("media\.export"\)/);
  assert.match(runtime, /ui\.openView\("export"\)/);

  assert.match(view, /openplayer\.media\.currentSegment/);
  assert.match(view, /openplayer\.media\.exportSegment/);
  assert.match(view, /mp3/);
  assert.match(view, /m4a/);
  assert.match(view, /flac/);
  assert.match(view, /mp4/);
  assert.match(view, /mkv/);
  assert.match(view, /op-button--primary/);
  assert.match(view, /op-field/);
});
