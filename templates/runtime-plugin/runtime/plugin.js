/// <reference path="../../../packages/sdk/index.d.ts" />

"use strict";

openplayer.commands.register("plugin.example-action", async () => {
  await openplayer.media.openStreamDialog();
});

openplayer.onReady(async () => {
  const launchCount = (await openplayer.storage.get("launch.count")) ?? 0;
  await openplayer.storage.set("launch.count", Number(launchCount) + 1);
});
