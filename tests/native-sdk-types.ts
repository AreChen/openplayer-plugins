import type { NativeModuleContribution, NativeVideoPlan, OpenPlayerPluginApi } from "../packages/sdk/index";

declare const api: OpenPlayerPluginApi;
const module: NativeModuleContribution = {
  id: "enhance", protocol: "openplayer-native-v1", methods: ["describe"],
  targets: { "windows-x86_64": { entry: "bin/worker.exe", sha256: "0".repeat(64) } },
};
const format = {
  width: 1280, height: 720, frameRate: { numerator: 24, denominator: 1 },
  pixelFormat: "rgba8", colorSpace: "srgb",
} as const;
const plan: NativeVideoPlan = {
  input: format,
  stages: [{ moduleId: module.id, input: format, output: format, lookaheadFrames: 0, maxOutputFrames: 1 }],
};
async function verify() {
  if (!api.capabilities.has("native.process")) return;
  await api.native.start(module.id);
  const result = await api.native.call<{ name: string }>(module.id, "describe");
  const validated = await api.native.video.validatePlan(plan);
  const cannotExecute: false = validated.executable;
  await api.log.info(`${result.name} ${cannotExecute}`);
  if (api.capabilities.has("native.video") && api.capabilities.hasPermission("native.video")) {
    const attached = await api.native.video.attach(module.id, { inputConversion: "sdr-bt709", frameRateLimit: 15, settings: { gpu_uuid: "GPU-example" } });
    // @ts-expect-error host conversion is a bounded option, not an arbitrary filter graph
    await api.native.video.attach(module.id, { inputConversion: "lavfi=arbitrary" });
    const enabled: boolean = attached.filterEnabled;
    await api.native.video.status(module.id);
    const refreshQueued: boolean = await api.native.video.refreshPaused(module.id);
    void refreshQueued;
    await api.native.video.detach(module.id);
    void enabled;
  }
  await api.native.stopAll();
}
void verify;
