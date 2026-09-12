import type { NativeModuleContribution, NativeVideoAttachOptions, NativeVideoPlan, NativeVideoStatus, OpenPlayerPluginApi } from "../packages/sdk/index";

declare const api: OpenPlayerPluginApi;
const module: NativeModuleContribution = {
  id: "enhance", protocol: "openplayer-native-v1", methods: ["describe"],
  targets: { "windows-x86_64": { entry: "bin/worker.exe", sha256: "0".repeat(64) } },
};
const videoModules: NativeModuleContribution[] = (["vapoursynth-rgb-v1", "present-rgba-v1"] as const).map(
  (videoAdapter) => ({
    ...module,
    videoAdapter,
  } satisfies NativeModuleContribution),
);
const presentationModule: NativeModuleContribution = {
  ...module, videoAdapter: "present-rgba-v1", methods: ["frames.open", "frames.status", "frames.close"],
};
// @ts-expect-error unknown adapters are not part of the host contract
const unknownAdapter: NativeModuleContribution["videoAdapter"] = "present-rgba-v2";
const legacyStatus: NativeVideoStatus = { supported: true, running: true, attached: true, filterEnabled: true };
const presentationStatus: NativeVideoStatus = { ...legacyStatus, filterEnabled: false, presentationActive: true };
void videoModules;
void presentationModule;
void presentationStatus;
void unknownAdapter;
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
    const presentationOptions: NativeVideoAttachOptions = {
      width: 1920, height: 1080, frameRateLimit: 30, adapterLuid: "000000000002655b",
    };
    await api.native.video.attach(presentationModule.id, presentationOptions);
    await api.native.video.attach(presentationModule.id, { width: 960, height: 540, adapterLuid: "000000000002655b" });
    // @ts-expect-error a presentation adapter uses a LUID string, not a device ordinal
    await api.native.video.attach(presentationModule.id, { adapterLuid: 1 });
    // @ts-expect-error custom top-level options do not weaken known dimension types
    await api.native.video.attach(module.id, { width: "1920", adapterLuid: "000000000002655b" });
    // @ts-expect-error host conversion is a bounded option, not an arbitrary filter graph
    await api.native.video.attach(module.id, { inputConversion: "lavfi=arbitrary" });
    const enabled: boolean = attached.filterEnabled;
    const presenting: boolean | undefined = attached.presentationActive;
    void presenting;
    await api.native.video.status(module.id);
    const refreshQueued: boolean = await api.native.video.refreshPaused(module.id);
    void refreshQueued;
    await api.native.video.detach(module.id);
    void enabled;
  }
  await api.native.stopAll();
}
void verify;
