/// <reference path="../../../packages/sdk/index.d.ts" />

"use strict";

openplayer.commands.register("plugin.open-multi-stream-wall", async () => {
  await openplayer.ui.openView("wall");
});

openplayer.onReady(async () => {
  const launchCount = Number((await openplayer.storage.get("runtime.launchCount")) ?? 0);
  await openplayer.storage.set("runtime.launchCount", launchCount + 1);
});
