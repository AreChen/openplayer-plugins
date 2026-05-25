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
  const launchCount = (await openplayer.storage.get("runtime.launchCount")) ?? 0;
  await openplayer.storage.set("runtime.launchCount", Number(launchCount) + 1);
});

openplayer.commands.register("plugin.open-network-stream", async () => {
  await openplayer.media.openStreamDialog();
});
