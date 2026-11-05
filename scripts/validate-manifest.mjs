import { promises as fs } from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { validateNativeModules, validateNativeFiles } from "./validate-native.mjs";

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const pluginsDir = path.join(rootDir, "plugins");
const maxPluginStorageDefaultKeys = 256;
const supportedRuntimeKinds = new Set(["manifest", "webviewJs"]);
const supportedRuntimeEvents = new Set([
  "app.ready",
  "media.opening",
  "media.loaded",
  "playback.snapshot",
  "playback.started",
  "playback.paused",
  "playback.ended",
  "playback.stopped",
  "playback.seeked",
  "playback.volumeChanged",
  "playback.speedChanged",
  "tracks.changed",
  "playlist.changed",
  "recording.changed",
  "theme.changed",
  "window.fullscreenChanged",
  "plugin.view.opened",
  "plugin.view.closed",
]);
const supportedSettingPlacements = new Set([
  "pluginSettings",
  "subtitleSettings",
  "captureSettings",
  "streamSettings",
  "controls.left",
  "controls.center",
  "controls.right",
  "contextMenu",
  "overlay.status",
  "playlist.actions",
]);
const supportedActionPlacements = new Set([
  "controls.left",
  "controls.center",
  "controls.right",
  "contextMenu",
  "overlay.status",
  "playlist.actions",
]);
const supportedSettingKinds = new Set(["text", "number", "boolean", "select", "color", "directory"]);
const supportedViewPresentations = new Set(["overlay", "sidePanel"]);
const supportedCapabilityKinds = new Set([
  "nativeTool",
  "subtitleStyle",
  "capture",
  "streamSource",
  "audioTool",
  "subtitleTool",
  "mpvControl",
]);
const supportedPermissions = new Set([
  "native.process",
  "native.video",
  "mpv.subtitleStyle",
  "mpv.loadOptions",
  "mpv.capture",
  "mpv.wall",
  "mpv.core",
  "mpv.filters",
  "mpv.osd",
  "mpv.scriptMessage",
  "media.openStream",
  "media.export",
  "filesystem.pick",
  "filesystem.reveal",
  "network.request",
  "audio.extract",
  "subtitle.read",
  "subtitle.write",
]);
const supportedActionCommands = new Set([
  "player.openMedia",
  "player.openStream",
  "player.openStreamDialog",
  "player.captureScreenshot",
  "player.startRecording",
  "player.stopRecording",
  "player.toggleRecording",
  "player.togglePlayback",
  "player.stop",
  "player.restart",
  "player.togglePlaylist",
  "player.toggleTracks",
  "player.toggleLoop",
  "player.toggleSpeed",
  "window.toggleFullscreen",
  "window.toggleAlwaysOnTop",
  "app.openSettings",
]);
const supportedActionIcons = new Set([
  "folder",
  "folderAdd",
  "play",
  "pause",
  "stop",
  "restart",
  "list",
  "tracks",
  "settings",
  "fullscreen",
  "pin",
  "plugin",
  "camera",
  "sparkles",
  "frames",
  "record",
  "stream",
  "tv",
  "info",
]);

export async function discoverPluginDirectories() {
  let entries;
  try {
    entries = await fs.readdir(pluginsDir, { withFileTypes: true });
  } catch (error) {
    if (error.code === "ENOENT") {
      return [];
    }
    throw error;
  }

  return entries
    .filter((entry) => entry.isDirectory())
    .map((entry) => path.join(pluginsDir, entry.name))
    .sort((left, right) => left.localeCompare(right));
}

export async function validatePluginDirectory(pluginDir) {
  const manifestPath = path.join(pluginDir, "manifest.json");
  const manifest = JSON.parse(await fs.readFile(manifestPath, "utf8"));
  validateManifest(manifest, path.basename(pluginDir));
  await validatePackagePaths(pluginDir);
  await validateNativeFiles(pluginDir, manifest.contributes?.nativeModules ?? []);
  return { manifest, manifestPath, pluginDir };
}

export function validateManifest(manifest, fallbackId) {
  if (!isRecord(manifest)) {
    throw new Error(`${fallbackId}: manifest must be an object`);
  }

  for (const field of ["id", "name", "version", "entry"]) {
    if (!isNonEmptyString(manifest[field])) {
      throw new Error(`${fallbackId}: manifest.${field} must be a non-empty string`);
    }
  }
  const apiVersion = manifest.apiVersion ?? "1";
  if (apiVersion !== "1") {
    throw new Error(`${manifest.id}: unsupported apiVersion ${apiVersion}`);
  }
  if (manifest.minHostVersion !== undefined && !isSimpleSemver(manifest.minHostVersion)) {
    throw new Error(`${manifest.id}: minHostVersion must use major.minor.patch`);
  }
  if (manifest.author !== undefined && !isNonEmptyString(manifest.author)) {
    throw new Error(`${manifest.id}: author must be a non-empty string`);
  }
  if (manifest.updateUrl !== undefined && !isHttpUrl(manifest.updateUrl)) {
    throw new Error(`${manifest.id}: updateUrl must be an http or https URL`);
  }

  const runtimeKind = manifest.runtime?.kind ?? "manifest";
  if (!supportedRuntimeKinds.has(runtimeKind)) {
    throw new Error(`${manifest.id}: unsupported runtime kind ${runtimeKind}`);
  }
  if (runtimeKind === "webviewJs" && !isSafeRelativePath(manifest.runtime?.entry)) {
    throw new Error(`${manifest.id}: webviewJs runtime entry must be a safe relative path`);
  }
  validateRuntimeEvents(manifest.id, manifest.runtime?.events);

  const contributes = isRecord(manifest.contributes) ? manifest.contributes : {};
  validateArray(contributes.settings, (setting) => validateSetting(manifest.id, setting));
  validateArray(contributes.actions, (action) => validateAction(manifest.id, action));
  validateArray(contributes.themes, (theme) => validateTheme(manifest.id, theme));
  validateArray(contributes.capabilities, (capability) => validateCapability(manifest.id, capability));
  validateStorageContribution(manifest.id, contributes.storage);
  validateNativeModules(contributes.nativeModules, (contributes.capabilities ?? []).flatMap((c) => c.permissions ?? []));
  const settingsById = new Map((contributes.settings ?? []).map((setting) => [setting.id, setting]));
  validateArray(contributes.views, (view) => validateView(manifest.id, view, settingsById));
}

async function validatePackagePaths(pluginDir) {
  const entries = await walk(pluginDir);
  for (const entry of entries) {
    const relativePath = path.relative(pluginDir, entry).replaceAll(path.sep, "/");
    if (!isSafeRelativePath(relativePath)) {
      throw new Error(`${path.basename(pluginDir)}: unsafe package path ${relativePath}`);
    }
  }
}

function validateRuntimeEvents(pluginId, events) {
  if (events === undefined) {
    return;
  }
  if (!Array.isArray(events)) {
    throw new Error(`${pluginId}: runtime.events must be an array`);
  }
  for (const event of events) {
    if (!supportedRuntimeEvents.has(event)) {
      throw new Error(`${pluginId}: unsupported runtime event ${event}`);
    }
  }
}

function validateSetting(pluginId, setting) {
  validateRequiredStrings(pluginId, "setting", setting, ["id", "label", "kind", "placement"]);
  if (!supportedSettingKinds.has(setting.kind)) {
    throw new Error(`${pluginId}: unsupported setting kind ${setting.kind}`);
  }
  if (!supportedSettingPlacements.has(setting.placement)) {
    throw new Error(`${pluginId}: unsupported setting placement ${setting.placement}`);
  }
  if (setting.kind === "number") {
    for (const field of ["min", "max", "step"]) {
      if (setting[field] !== undefined && !Number.isFinite(setting[field])) {
        throw new Error(`${pluginId}: setting ${setting.id} ${field} must be a finite number`);
      }
    }
  }
  validateLocalizedMap(pluginId, setting.id, "labelI18n", setting.labelI18n);
  validateLocalizedMap(pluginId, setting.id, "descriptionI18n", setting.descriptionI18n);
}

function validateAction(pluginId, action) {
  validateRequiredStrings(pluginId, "action", action, ["id", "label", "placement", "command"]);
  if (!supportedActionPlacements.has(action.placement)) {
    throw new Error(`${pluginId}: unsupported action placement ${action.placement}`);
  }
  if (!isSupportedActionCommand(action.command)) {
    throw new Error(`${pluginId}: unsupported action command ${action.command}`);
  }
  if (action.icon !== undefined && !supportedActionIcons.has(action.icon)) {
    throw new Error(`${pluginId}: unsupported action icon ${action.icon}`);
  }
  if (action.args !== undefined && !isRecord(action.args)) {
    throw new Error(`${pluginId}: action ${action.id} args must be an object`);
  }
  if (action.args !== undefined && JSON.stringify(action.args).length > 4096) {
    throw new Error(`${pluginId}: action ${action.id} args are too large`);
  }
}

function validateView(pluginId, view, settingsById) {
  validateRequiredStrings(pluginId, "view", view, ["id", "title", "entry"]);
  if (!/^[a-z][a-z0-9]*(?:[._-][a-z0-9]+)*$/.test(view.id)) {
    throw new Error(`${pluginId}: view ${view.id} has an invalid id`);
  }
  if (!isSafeRelativePath(view.entry)) {
    throw new Error(`${pluginId}: view ${view.id} entry must be a safe relative path`);
  }
  if (view.presentation !== undefined && !supportedViewPresentations.has(view.presentation)) {
    throw new Error(`${pluginId}: view ${view.id} has an unsupported presentation ${view.presentation}`);
  }
  if (view.frameOpacitySetting !== undefined) {
    if (!isNonEmptyString(view.frameOpacitySetting)) {
      throw new Error(`${pluginId}: view ${view.id} frameOpacitySetting must be a non-empty string`);
    }
    if ((view.presentation ?? "overlay") !== "sidePanel") {
      throw new Error(`${pluginId}: view ${view.id} frameOpacitySetting requires sidePanel presentation`);
    }
    const setting = settingsById.get(view.frameOpacitySetting);
    if (!setting) {
      throw new Error(`${pluginId}: view ${view.id} frameOpacitySetting references unknown setting ${view.frameOpacitySetting}`);
    }
    if (setting.kind !== "number") {
      throw new Error(`${pluginId}: view ${view.id} frameOpacitySetting must reference a number setting`);
    }
  }
  validateLocalizedMap(pluginId, view.id, "titleI18n", view.titleI18n);
  validateLocalizedMap(pluginId, view.id, "descriptionI18n", view.descriptionI18n);
}

function validateCapability(pluginId, capability) {
  validateRequiredStrings(pluginId, "capability", capability, ["id", "name", "kind"]);
  if (!supportedCapabilityKinds.has(capability.kind)) {
    throw new Error(`${pluginId}: unsupported capability kind ${capability.kind}`);
  }
  if (capability.permissions === undefined) {
    return;
  }
  if (!Array.isArray(capability.permissions)) {
    throw new Error(`${pluginId}: capability ${capability.id} permissions must be an array`);
  }
  for (const permission of capability.permissions) {
    if (!supportedPermissions.has(permission)) {
      throw new Error(`${pluginId}: unsupported permission ${permission}`);
    }
  }
}

function validateStorageContribution(pluginId, storage) {
  if (storage === undefined) {
    return;
  }
  if (!isRecord(storage)) {
    throw new Error(`${pluginId}: contributes.storage must be an object`);
  }
  if (!Number.isInteger(storage.version) || storage.version < 1) {
    throw new Error(`${pluginId}: contributes.storage version must be a positive integer`);
  }
  if (storage.defaults === undefined) {
    return;
  }
  if (!isRecord(storage.defaults)) {
    throw new Error(`${pluginId}: contributes.storage defaults must be an object`);
  }
  if (Object.keys(storage.defaults).length > maxPluginStorageDefaultKeys) {
    throw new Error(`${pluginId}: plugin storage defaults define too many keys`);
  }
  for (const [key, value] of Object.entries(storage.defaults)) {
    if (!isValidStorageKey(key)) {
      throw new Error(`${pluginId}: contributes.storage default key is invalid: ${key}`);
    }
    if (JSON.stringify(value).length > 64 * 1024) {
      throw new Error(`${pluginId}: contributes.storage default ${key} is too large`);
    }
  }
}

function isSupportedActionCommand(command) {
  return supportedActionCommands.has(command) || /^plugin\.[a-z][a-z0-9-]*(\.[a-z][a-z0-9-]*)*$/.test(command);
}

function validateTheme(pluginId, theme) {
  validateRequiredStrings(pluginId, "theme", theme, ["id", "name", "version"]);
  if (!isRecord(theme.tokens)) {
    throw new Error(`${pluginId}: theme ${theme.id} must include tokens`);
  }
}

function validateRequiredStrings(pluginId, kind, value, fields) {
  if (!isRecord(value)) {
    throw new Error(`${pluginId}: ${kind} must be an object`);
  }
  for (const field of fields) {
    if (!isNonEmptyString(value[field])) {
      throw new Error(`${pluginId}: ${kind}.${field} must be a non-empty string`);
    }
  }
}

function validateLocalizedMap(pluginId, settingId, field, values) {
  if (values === undefined) {
    return;
  }
  if (!isRecord(values)) {
    throw new Error(`${pluginId}: setting ${settingId} ${field} must be an object`);
  }
  for (const [locale, text] of Object.entries(values)) {
    if (!/^[A-Za-z0-9_-]{1,16}$/.test(locale) || !isNonEmptyString(text)) {
      throw new Error(`${pluginId}: setting ${settingId} ${field} has invalid localized text`);
    }
  }
}

function validateArray(value, validateItem) {
  if (value === undefined) {
    return;
  }
  if (!Array.isArray(value)) {
    throw new Error("contribution groups must be arrays");
  }
  for (const item of value) {
    validateItem(item);
  }
}

async function walk(directory) {
  const entries = await fs.readdir(directory, { withFileTypes: true });
  const files = [];
  for (const entry of entries) {
    const fullPath = path.join(directory, entry.name);
    if (entry.isDirectory()) {
      files.push(...(await walk(fullPath)));
    } else if (entry.isFile()) {
      files.push(fullPath);
    } else {
      throw new Error(`${path.basename(directory)}: package entries must be files or directories`);
    }
  }
  return files.sort((left, right) => left.localeCompare(right));
}

function isRecord(value) {
  return Boolean(value) && typeof value === "object" && !Array.isArray(value);
}

function isNonEmptyString(value) {
  return typeof value === "string" && value.trim().length > 0;
}

function isSimpleSemver(value) {
  return typeof value === "string" && /^\d+\.\d+\.\d+$/.test(value);
}

function isValidStorageKey(value) {
  return (
    typeof value === "string" &&
    value.length > 0 &&
    value.length <= 128 &&
    !value.startsWith(".") &&
    !value.endsWith(".") &&
    !value.includes("..") &&
    /^[A-Za-z0-9._-]+$/.test(value)
  );
}

function isHttpUrl(value) {
  if (!isNonEmptyString(value) || value.length > 2048 || /\s/.test(value)) {
    return false;
  }
  try {
    const url = new URL(value);
    return url.protocol === "http:" || url.protocol === "https:";
  } catch {
    return false;
  }
}

function isSafeRelativePath(value) {
  if (!isNonEmptyString(value) || value.includes("\\") || path.isAbsolute(value)) {
    return false;
  }
  return value
    .split("/")
    .every((segment) => segment.length > 0 && segment !== "." && segment !== "..");
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const pluginDirs = await discoverPluginDirectories();
  for (const pluginDir of pluginDirs) {
    const { manifest } = await validatePluginDirectory(pluginDir);
    console.log(`validated ${manifest.id}@${manifest.version}`);
  }
  if (pluginDirs.length === 0) {
    console.log("no plugins found");
  }
}
