import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { validateManifest } from "../scripts/validate-manifest.mjs";

test("shared enhancement and frame icons are valid action icons", async () => {
  const manifest = JSON.parse(await readFile(new URL("../plugins/capture-tools/manifest.json", import.meta.url), "utf8"));
  for (const icon of ["sparkles", "frames"]) {
    manifest.contributes.actions[0].icon = icon;
    assert.doesNotThrow(() => validateManifest(manifest, manifest.id));
  }
});
