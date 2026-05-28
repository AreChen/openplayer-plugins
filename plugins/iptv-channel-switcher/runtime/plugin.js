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
  if (!openplayer.capabilities.has("media.openStream")) {
    await openplayer.ui.toast(`OpenPlayer ${openplayer.host.version} cannot open plugin streams yet.`);
    return;
  }
  if (!openplayer.capabilities.hasPermission("network.request")) {
    await openplayer.ui.toast("IPTV needs network permission to refresh channel lists.");
    return;
  }

  const launchCount = Number((await openplayer.storage.get("runtime.launchCount")) ?? 0);
  await openplayer.storage.set("runtime.launchCount", launchCount + 1);
});

openplayer.commands.register("plugin.open-iptv-channel-switcher", async () => {
  if (!openplayer.capabilities.has("plugin.views")) {
    await openplayer.ui.toast(`OpenPlayer ${openplayer.host.version} cannot open plugin views yet.`);
    return;
  }
  if (!openplayer.capabilities.has("media.openStream")) {
    await openplayer.ui.toast(`OpenPlayer ${openplayer.host.version} cannot open plugin streams yet.`);
    return;
  }

  await openplayer.ui.openView("channels");
});
