/// <reference path="../../../packages/sdk/index.d.ts" />

"use strict";

openplayer.commands.register("plugin.open-multi-stream-wall", async () => {
  if (!openplayer.capabilities.has("mpv.wall")) {
    await openplayer.ui.toast(`OpenPlayer ${openplayer.host.version} does not support native stream walls.`);
    return;
  }
  await openplayer.ui.openView("wall");
});

openplayer.onReady(async () => {
  const launchCount = Number((await openplayer.storage.get("runtime.launchCount")) ?? 0);
  await openplayer.storage.set("runtime.launchCount", launchCount + 1);
});
