/// <reference path="../../packages/sdk/index.d.ts" />
"use strict";

openplayer.commands.register("plugin.native-example", async () => {
  if (!openplayer.capabilities.has("native.process")) {
    await openplayer.ui.toast("This example requires a development host with native.process.");
    return;
  }
  const modules = await openplayer.native.list();
  if (!modules.some((module) => module.id === "echo" && module.supported)) {
    await openplayer.ui.toast("The example has no executable for this platform.");
    return;
  }
  // User confirmation is intentionally not part of a timed command callback.
  void run().catch((error) => openplayer.log.error(String(error)));
});

async function run() {
  try {
    await openplayer.native.start("echo");
    const response = await openplayer.native.call("echo", "echo", { message: "Native module ready" });
    if (response && typeof response === "object" && "message" in response && typeof response.message === "string") {
      await openplayer.ui.toast(response.message);
    }
  } finally {
    await openplayer.native.stop("echo");
  }
}
