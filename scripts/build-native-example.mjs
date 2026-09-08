import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { promises as fs } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { validatePluginDirectory } from "./validate-manifest.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const os = { win32: "windows", darwin: "macos", linux: "linux" }[process.platform];
const arch = { x64: "x86_64", arm64: "aarch64" }[process.arch];
if (!os || !arch) throw new Error("unsupported native example build platform");
execFileSync("rtk", ["proxy", "cargo", "build", "--locked", "--release", "--manifest-path", "packages/native-sdk/Cargo.toml", "--example", "echo"], { cwd: root, stdio: "inherit" });
const name = `echo${os === "windows" ? ".exe" : ""}`;
const bytes = await fs.readFile(path.join(root, "packages/native-sdk/target/release/examples", name));
const output = path.join(root, ".native-example");
await fs.mkdir(path.join(output, "bin"), { recursive: true });
await fs.writeFile(path.join(output, "bin", name), bytes, { mode: 0o700 });
await fs.copyFile(path.join(root, "examples/native-module/runtime.js"), path.join(output, "runtime.js"));
const manifest = {
  id: "dev.openplayer.example.native", name: "Native SDK Example", version: "0.1.0", apiVersion: "1",
  entry: "manifest", description: "Development-only native RPC verification example.",
  runtime: { kind: "webviewJs", entry: "runtime.js", sandbox: "openplayer-worker" },
  contributes: {
    capabilities: [{ id: "native-example", name: "Native example", kind: "nativeTool", permissions: ["native.process"] }],
    nativeModules: [{ id: "echo", protocol: "openplayer-native-v1", methods: ["echo", "describe"],
      targets: { [`${os}-${arch}`]: { entry: `bin/${name}`, sha256: createHash("sha256").update(bytes).digest("hex") } } }],
    actions: [{ id: "native-example", label: "Native SDK Example", placement: "contextMenu", command: "plugin.native-example", icon: "plugin" }],
  },
};
await fs.writeFile(path.join(output, "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
await validatePluginDirectory(output);
console.log(`Validated development example directory: ${output}`);
console.log("Not installed or added to the official plugin catalog.");
