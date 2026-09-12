import test from "node:test";
import assert from "node:assert/strict";
import { mkdtemp, writeFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { createHash } from "node:crypto";
import { validateNativeModules, validateNativeFiles } from "../scripts/validate-native.mjs";

const module = () => ({ id: "enhance", protocol: "openplayer-native-v1", methods: ["echo"],
  targets: { "windows-x86_64": { entry: "worker.exe", sha256: "0".repeat(64) } } });

test("native manifest boundaries match host", () => {
  assert.doesNotThrow(() => validateNativeModules([module()], ["native.process"]));
  assert.throws(() => validateNativeModules([module()], []));
  assert.throws(() => validateNativeModules([module(), module()], ["native.process"]));
  for (const entry of ["../evil.exe", "/evil.exe", "C:/evil.exe", "bin\\evil.exe", "x.cmd", "a//b.exe"]) {
    const m = module(); m.targets["windows-x86_64"].entry = entry;
    assert.throws(() => validateNativeModules([m], ["native.process"]));
  }
  for (const methods of [[], ["host.initialize"], ["a", "a"]]) {
    assert.throws(() => validateNativeModules([{ ...module(), methods }], ["native.process"]));
  }
  assert.throws(() => validateNativeModules([{ ...module(), arbitrary: true }], ["native.process"]));
});

test("packaging verifies the actual native executable digest", async () => {
  const dir = await mkdtemp(path.join(tmpdir(), "openplayer-native-"));
  try {
    const m = module();
    await writeFile(path.join(dir, "worker.exe"), "fixture");
    await assert.rejects(validateNativeFiles(dir, [m]), /sha256 mismatch/);
    m.targets["windows-x86_64"].sha256 = createHash("sha256").update("fixture").digest("hex");
    await validateNativeFiles(dir, [m]);
    await writeFile(path.join(dir, "worker.exe"), "changed");
    await assert.rejects(validateNativeFiles(dir, [m]), /sha256 mismatch/);
  } finally { await rm(dir, { recursive: true, force: true }); }
});

for (const videoAdapter of ["vapoursynth-rgb-v1", "present-rgba-v1"]) test(`${videoAdapter} requires permissions, frame methods and Windows x64`, () => {
  const m = { ...module(), videoAdapter, methods: ["frames.open", "frames.status", "frames.close"] };
  const permissions = ["native.process", "native.video"];
  assert.doesNotThrow(() => validateNativeModules([m], permissions));
  for (const permission of permissions) {
    assert.throws(() => validateNativeModules([m], [permission]));
  }
  for (const missing of m.methods) {
    assert.throws(() => validateNativeModules([{ ...m, methods: m.methods.filter((method) => method !== missing) }], permissions));
  }
  for (const platform of ["windows-aarch64", "linux-x86_64", "macos-x86_64"]) {
    const targets = { [platform]: m.targets["windows-x86_64"] };
    assert.throws(() => validateNativeModules([{ ...m, targets }], permissions));
    assert.throws(() => validateNativeModules([{ ...m, targets: { ...m.targets, ...targets } }], permissions));
  }
  for (const videoAdapter of ["arbitrary.py", "present-rgba-v2", "", null, true]) {
    assert.throws(() => validateNativeModules([{ ...m, videoAdapter }], permissions));
  }
});
