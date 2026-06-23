/// <reference path="../../../packages/sdk/index.d.ts" />

"use strict";

openplayer.commands.register("plugin.open-segment-export", async () => {
  if (!openplayer.capabilities.has("plugin.views")) {
    await openplayer.ui.toast(`OpenPlayer ${openplayer.host.version} cannot open plugin views yet.`);
    return;
  }
  if (!openplayer.capabilities.has("media.segmentExport")) {
    await openplayer.ui.toast(`OpenPlayer ${openplayer.host.version} cannot export media segments yet.`);
    return;
  }
  if (!openplayer.capabilities.hasPermission("media.export")) {
    await openplayer.ui.toast("Segment Export needs media export permission.");
    return;
  }

  await openplayer.ui.openView("export");
});
