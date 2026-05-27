/// <reference path="../../../packages/sdk/index.d.ts" />

"use strict";

const HTTP_HLS_PATTERN = /^https?:\/\/.*\.m3u8(?:[?#].*)?$/i;

openplayer.media.onBeforeOpen((media) => {
  if (!media || typeof media.path !== "string" || !HTTP_HLS_PATTERN.test(media.path)) {
    return null;
  }

  return {
    loadOptions: {
      demuxer: "+lavf",
      "demuxer-lavf-format": "hls",
    },
  };
});

openplayer.onReady(async () => {
  const compatibility = openplayer.api.compatibility;
  if (!openplayer.capabilities.has("media.openStream")) {
    await openplayer.ui.toast(`OpenPlayer ${compatibility.hostVersion} cannot open plugin streams yet.`);
    return;
  }

  const launchCount = (await openplayer.storage.get("runtime.launchCount")) ?? 0;
  await openplayer.storage.set("runtime.launchCount", Number(launchCount) + 1);
});

openplayer.commands.register("plugin.open-network-stream", async () => {
  if (!openplayer.capabilities.has("media.openStream")) {
    await openplayer.ui.toast(`OpenPlayer ${openplayer.api.compatibility.hostVersion} cannot open plugin streams yet.`);
    return;
  }

  await openplayer.media.openStreamDialog();
});
