import { promises as fs } from "node:fs";
import { createHash } from "node:crypto";
import path from "node:path";

const platforms = new Set(["windows-x86_64", "windows-aarch64", "linux-x86_64", "linux-aarch64", "macos-x86_64", "macos-aarch64"]);
const identifier = (value) => typeof value === "string" && /^[A-Za-z0-9._-]{1,96}$/.test(value);
const record = (value) => value && typeof value === "object" && !Array.isArray(value);
const fields = (value, allowed) => record(value) && Object.keys(value).every((key) => allowed.includes(key));

export function validateNativeModules(modules, permissions) {
  if (modules === undefined) return;
  if (!Array.isArray(modules) || modules.length > 4) throw new Error("nativeModules requires at most four modules");
  if (modules.length && !permissions.includes("native.process")) throw new Error("nativeModules requires native.process");
  const ids = new Set();
  for (const module of modules) {
    if (!fields(module, ["id", "protocol", "methods", "targets", "videoAdapter"]) || !identifier(module.id) || ids.has(module.id)
      || module.protocol !== "openplayer-native-v1") throw new Error("invalid native module identity or protocol");
    ids.add(module.id);
    if (!Array.isArray(module.methods) || module.methods.length < 1 || module.methods.length > 64
      || new Set(module.methods).size !== module.methods.length
      || module.methods.some((m) => !identifier(m) || m.startsWith("host."))) throw new Error("invalid native methods");
    if (!record(module.targets) || Object.keys(module.targets).length < 1 || Object.keys(module.targets).length > 6) throw new Error("invalid native targets");
    if (module.videoAdapter !== undefined && (!["vapoursynth-rgb-v1", "present-rgba-v1"].includes(module.videoAdapter)
      || !permissions.includes("native.video")
      || !["frames.open", "frames.status", "frames.close"].every((m) => module.methods.includes(m))
      || Object.keys(module.targets).some((p) => p !== "windows-x86_64"))) throw new Error("invalid native video adapter declaration");
    for (const [platform, target] of Object.entries(module.targets)) {
      if (!platforms.has(platform) || !fields(target, ["entry", "sha256", "args"])) throw new Error("invalid native target");
      if (typeof target.entry !== "string" || Buffer.byteLength(target.entry) > 240 || /[\\:\0]/.test(target.entry)
        || target.entry.split("/").some((p) => !p || p === "." || p === "..")
        || (platform.startsWith("windows-") && !target.entry.endsWith(".exe"))) throw new Error("unsafe native entry");
      if (typeof target.sha256 !== "string" || !/^[a-fA-F0-9]{64}$/.test(target.sha256)) throw new Error("invalid native sha256");
      const args = target.args ?? [];
      if (target.args === null || !Array.isArray(args) || args.length > 16 || args.some((a) => typeof a !== "string" || Buffer.byteLength(a) > 1024 || a.includes("\0"))) throw new Error("invalid native args");
    }
  }
}

export async function validateNativeFiles(directory, modules) {
  const root = await fs.realpath(directory);
  for (const module of modules) for (const target of Object.values(module.targets)) {
    const file = await fs.realpath(path.join(root, target.entry));
    const relative = path.relative(root, file);
    if (relative.startsWith(`..${path.sep}`) || relative === ".." || path.isAbsolute(relative)) throw new Error("native file is outside package");
    const stat = await fs.stat(file);
    if (!stat.isFile() || stat.size > 128 * 1024 * 1024) throw new Error("native executable missing or oversized");
    const hash = createHash("sha256").update(await fs.readFile(file)).digest("hex");
    if (hash !== target.sha256.toLowerCase()) throw new Error("native executable sha256 mismatch");
  }
}
