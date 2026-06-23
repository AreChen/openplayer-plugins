import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";
import vm from "node:vm";

const helperPath = resolve("plugins/iptv-channel-switcher/view/iptv.js");

function loadIptvHelpers() {
  const code = readFileSync(helperPath, "utf8");
  const sandbox = { window: {}, globalThis: {} };
  sandbox.globalThis = sandbox.window;
  vm.runInNewContext(code, sandbox, { filename: helperPath });
  return sandbox.window.OpenPlayerIptv;
}

function loadInlineViewIptvHelpers() {
  const html = readFileSync(resolve("plugins/iptv-channel-switcher/view/index.html"), "utf8");
  const match = /<script>\s*([\s\S]*?attachOpenPlayerIptv[\s\S]*?)\s*<\/script>/.exec(html);
  assert.ok(match, "view should include the IPTV parser bootstrap script");
  const sandbox = { window: {}, globalThis: {} };
  sandbox.globalThis = sandbox.window;
  vm.runInNewContext(match[1], sandbox, { filename: "plugins/iptv-channel-switcher/view/index.html" });
  return sandbox.window.OpenPlayerIptv;
}

function plain(value) {
  return JSON.parse(JSON.stringify(value));
}

const samplePlaylist = `#EXTM3U
#PLAYLIST: IPTV Channel List
#AUTHOR: Jenkins Auto Build
#DATE: 2026-05-27 05:36:34
#EXTINF:-1 tvg-name="CCTV1[1080][S]" tvg-logo="https://gitee.com/mytv-android/myTVlogo/raw/main/img/CCTV1.png" group-title="央视频道" response-time="31ms",CCTV1
http://example.test/live/cctv1-fast.m3u8
#EXTINF:-1 tvg-name="CCTV1[720][S]" tvg-logo="https://gitee.com/mytv-android/myTVlogo/raw/main/img/CCTV1.png" group-title="央视频道" response-time="120ms",CCTV-1
http://example.test/live/cctv1-backup.m3u8
#EXTINF:-1 tvg-name="CCTV1[720][S]" tvg-logo="https://gitee.com/mytv-android/myTVlogo/raw/main/img/CCTV1.png" group-title="央视频道" response-time="120ms",CCTV-1
http://example.test/live/cctv1-backup.m3u8
#EXTINF:-1 tvg-name="凤凰中文[576][S]" tvg-logo="https://gitee.com/mytv-android/myTVlogo/raw/main/img/凤凰中文.png" group-title="其他频道" response-time="50ms",凤凰中文
https://example.test/live/phoenix.m3u8
`;

test("parses best-fan style M3U8 files into channels with grouped sources", () => {
  const iptv = loadIptvHelpers();

  const result = iptv.parseM3uPlaylist(samplePlaylist, { sourceId: "all-status" });

  assert.equal(result.playlistTitle, "IPTV Channel List");
  assert.equal(result.generatedAt, "2026-05-27 05:36:34");
  assert.equal(result.channels.length, 2);

  const [cctv1, phoenix] = result.channels;
  assert.equal(cctv1.name, "CCTV1");
  assert.equal(cctv1.group, "央视频道");
  assert.equal(cctv1.logoUrl, "https://gitee.com/mytv-android/myTVlogo/raw/main/img/CCTV1.png");
  assert.equal(cctv1.streams.length, 2);
  assert.deepEqual(
    plain(cctv1.streams.map((stream) => ({
      label: stream.label,
      quality: stream.quality,
      responseTimeMs: stream.responseTimeMs,
      url: stream.url,
    }))),
    [
      {
        label: "CCTV1",
        quality: 1080,
        responseTimeMs: 31,
        url: "http://example.test/live/cctv1-fast.m3u8",
      },
      {
        label: "CCTV-1",
        quality: 720,
        responseTimeMs: 120,
        url: "http://example.test/live/cctv1-backup.m3u8",
      },
    ],
  );
  assert.equal(phoenix.name, "凤凰中文");
  assert.equal(phoenix.streams[0].sourceId, "all-status");
});

test("filters channels by search text and group", () => {
  const iptv = loadIptvHelpers();
  const { channels } = iptv.parseM3uPlaylist(samplePlaylist, { sourceId: "all-status" });

  assert.deepEqual(
    plain(iptv.filterChannels(channels, { query: "cctv", group: "央视频道" }).map((channel) => channel.name)),
    ["CCTV1"],
  );
  assert.deepEqual(
    plain(iptv.filterChannels(channels, { query: "凤凰", group: "全部" }).map((channel) => channel.name)),
    ["凤凰中文"],
  );
});

test("custom view inline parser matches the packaged parser behavior", () => {
  const iptv = loadInlineViewIptvHelpers();
  const result = iptv.parseM3uPlaylist(samplePlaylist, { sourceId: "all-status" });

  assert.equal(result.channelCount, 2);
  assert.equal(result.streamCount, 3);
  assert.equal(result.channels[0].name, "CCTV1");
  assert.equal(result.channels[0].streams.length, 2);
});

test("builds compact playlist metadata for plugin storage", () => {
  const iptv = loadIptvHelpers();
  const result = iptv.parseM3uPlaylist(samplePlaylist, { sourceId: "all-status" });
  const summary = iptv.compactPlaylistState({
    ...result,
    sourceName: "All channels with status",
    sourceUrl: "https://raw.githubusercontent.com/best-fan/iptv-sources/main/cn_all_status.m3u8",
    fetchedAt: "2026-05-27 06:00:00",
  });

  assert.deepEqual(plain(Object.keys(summary).sort()), [
    "channelCount",
    "fetchedAt",
    "generatedAt",
    "playlistTitle",
    "sourceId",
    "sourceName",
    "sourceUrl",
    "streamCount",
  ]);
  assert.equal(summary.channelCount, 2);
  assert.equal(summary.streamCount, 3);
  assert.equal(Object.hasOwn(summary, "channels"), false);
  assert.equal(Object.hasOwn(summary, "groups"), false);
  assert.ok(Buffer.byteLength(JSON.stringify(summary), "utf8") < 1024);
});

test("builds chunked playlist cache values under the host storage limit", () => {
  const iptv = loadIptvHelpers();
  const rows = ["#EXTM3U", "#PLAYLIST: IPTV Channel List", "#DATE: 2026-05-27 05:36:34"];
  for (let index = 0; index < 480; index += 1) {
    rows.push(
      `#EXTINF:-1 tvg-name="TEST${index}[1080][S]" tvg-logo="https://gitee.com/mytv-android/myTVlogo/raw/main/img/CCTV1.png" group-title="测试频道" response-time="${30 + index}ms",TEST${index}`,
    );
    rows.push(`https://example.test/live/${index}/playlist.m3u8?token=${"x".repeat(80)}`);
  }
  const result = iptv.parseM3uPlaylist(rows.join("\n"), { sourceId: "all-status" });
  const cache = iptv.buildPlaylistCache(result, {
    sourceName: "All channels with status",
    sourceUrl: "https://raw.githubusercontent.com/best-fan/iptv-sources/main/cn_all_status.m3u8",
    fetchedAt: "2026-05-27 06:00:00",
  });

  assert.ok(cache.chunks.length > 1);
  for (const chunk of cache.chunks) {
    assert.ok(Buffer.byteLength(JSON.stringify(chunk), "utf8") < 64 * 1024);
  }
  const restored = iptv.restorePlaylistCache(cache.meta, cache.chunks);
  assert.equal(restored.channelCount, 480);
  assert.equal(restored.channels[0].streams[0].url, "https://example.test/live/0/playlist.m3u8?token=" + "x".repeat(80));
});

test("source catalog includes retryable mirror URLs", () => {
  const iptv = loadIptvHelpers();
  const source = iptv.SOURCE_CATALOG.find((candidate) => candidate.id === "all");

  assert.ok(Array.isArray(source.urls));
  assert.equal(source.urls[0], source.url);
  assert.ok(source.urls.some((url) => url.includes("cdn.jsdelivr.net/gh/best-fan/iptv-sources@main/cn_all.m3u8")));
  assert.deepEqual(plain(iptv.sourceRequestUrls(source)), plain(source.urls));
});

test("logo candidates include GitHub and jsDelivr fallbacks for gitee logos", () => {
  const iptv = loadIptvHelpers();
  const candidates = iptv.logoCandidates("https://gitee.com/mytv-android/myTVlogo/raw/main/img/CCTV1.png");

  assert.deepEqual(plain(candidates), [
    "https://cdn.jsdelivr.net/gh/mytv-android/myTVlogo@main/img/CCTV1.png",
    "https://raw.githubusercontent.com/mytv-android/myTVlogo/main/img/CCTV1.png",
    "https://gitee.com/mytv-android/myTVlogo/raw/main/img/CCTV1.png",
  ]);
});

test("declares best-fan source catalog and HLS mpv load options", () => {
  const iptv = loadIptvHelpers();

  assert.equal(iptv.DEFAULT_SOURCE_ID, "all-status");
  assert.match(iptv.SOURCE_CATALOG[0].url, /best-fan\/iptv-sources\/main\/cn_all_status\.m3u8$/);
  assert.deepEqual(plain(iptv.streamLoadOptions("https://example.test/live/channel.m3u8?token=1")), {
    demuxer: "+lavf",
    "demuxer-lavf-format": "hls",
  });
  assert.deepEqual(plain(iptv.streamLoadOptions("rtmp://example.test/live/channel")), {});
});

test("plugin manifest exposes an IPTV channel switcher view with stream permissions", () => {
  const manifest = JSON.parse(readFileSync(resolve("plugins/iptv-channel-switcher/manifest.json"), "utf8"));

  assert.equal(manifest.id, "dev.openplayer.iptv.channel-switcher");
  assert.equal(manifest.version, "1.6.0");
  assert.deepEqual(manifest.contributes.capabilities[0].permissions, [
    "media.openStream",
    "mpv.loadOptions",
    "network.request",
  ]);
  assert.equal(manifest.runtime.entry, "runtime/plugin.js");
  assert.deepEqual(manifest.contributes.settings.map((setting) => setting.id), ["panel-opacity"]);
  assert.equal(manifest.contributes.settings[0].kind, "number");
  assert.equal(manifest.contributes.settings[0].defaultValue, 0.82);
  assert.equal(manifest.contributes.settings[0].min, 0.45);
  assert.equal(manifest.contributes.settings[0].max, 1);
  assert.equal(manifest.contributes.views[0].id, "channels");
  assert.equal(manifest.contributes.views[0].presentation, "sidePanel");
  assert.equal(manifest.contributes.views[0].frameOpacitySetting, "panel-opacity");
  assert.equal(manifest.contributes.views[0].entry, "view/index.html");
  assert.equal(manifest.contributes.actions[0].command, "plugin.open-iptv-channel-switcher");
  assert.deepEqual(
    manifest.contributes.actions.map((action) => action.icon),
    ["tv", "tv", "tv"],
  );
});

test("custom view wires playlist refresh, channel filtering, and stream playback", () => {
  const view = readFileSync(resolve("plugins/iptv-channel-switcher/view/index.html"), "utf8");

  assert.match(view, /id="sourceSelect"/);
  assert.match(view, /id="sourceMenu"/);
  assert.match(view, /id="refreshButton"/);
  assert.match(view, /id="channelSearch"/);
  assert.match(view, /network\.request/);
  assert.match(view, /player\.openStream/);
  assert.match(view, /streamLoadOptions/);
});

test("custom view uses chunked cache and retries source mirrors", () => {
  const view = readFileSync(resolve("plugins/iptv-channel-switcher/view/index.html"), "utf8");

  assert.doesNotMatch(view, /storage\.set\(cacheKey\([^)]*\),\s*cache\)/);
  assert.match(view, /loadCachedSource/);
  assert.match(view, /storePlaylistCache/);
  assert.match(view, /fetchPlaylistWithFallback/);
  assert.match(view, /sourceRequestUrls/);
  assert.match(view, /responseType:\s*"base64"/);
  assert.match(view, /bodyBase64/);
});

test("custom view renders as a compact right-side panel", () => {
  const view = readFileSync(resolve("plugins/iptv-channel-switcher/view/index.html"), "utf8");

  assert.match(view, /justify-content:\s*flex-end/);
  assert.match(view, /align-items:\s*stretch/);
  assert.match(view, /padding:\s*0/);
  assert.match(view, /width:\s*100%/);
  assert.match(view, /height:\s*100%/);
  assert.match(view, /border-radius:\s*14px/);
  assert.match(view, /grid-template-columns:\s*1fr/);
  assert.match(view, /\.combo-menu\s*\{[\s\S]*background:/);
  assert.match(view, /id="groupCombo"/);
  assert.match(view, /id="groupButton"/);
  assert.match(view, /id="groupMenu"/);
  assert.match(view, /renderGroupOptions/);
  assert.match(view, /syncGroupPicker/);
  assert.doesNotMatch(view, /<select class="select" id="groupSelect"/);
  assert.match(view, /\.combo-button\s*\{[\s\S]*display:\s*flex[\s\S]*align-items:\s*center/);
});

test("custom view uses standardized theme-aware OpenPlayer UI classes", () => {
  const view = readFileSync(resolve("plugins/iptv-channel-switcher/view/index.html"), "utf8");

  assert.match(view, /<main class="[^"]*\bop-view\b[^"]*"/);
  assert.match(view, /<header class="[^"]*\bop-toolbar\b[^"]*"/);
  assert.match(view, /<button class="[^"]*\bop-button\b[^"]*"/);
  assert.match(view, /<button class="[^"]*\bop-button--primary\b[^"]*"/);
  assert.match(view, /<input class="[^"]*\bop-input\b[^"]*"/);
  assert.match(view, /<button class="[^"]*\bop-select\b[^"]*"/);
  assert.match(view, /class="[^"]*\bop-empty\b[^"]*"/);
  assert.doesNotMatch(view, /class="button( button--primary)?"/);
  assert.doesNotMatch(view, /class="input"/);
  assert.doesNotMatch(view, /class="select combo-button"/);
});

test("custom view colors are driven by OpenPlayer theme tokens", () => {
  const view = readFileSync(resolve("plugins/iptv-channel-switcher/view/index.html"), "utf8");

  assert.match(view, /--accent:\s*var\(--op-accent/);
  assert.match(view, /--app-surface:\s*color-mix\(in srgb,\s*var\(--op-panel-strong[^;]*\)\s*88%,\s*transparent\)/);
  assert.match(view, /--surface:\s*color-mix\(in srgb,\s*var\(--op-surface[^;]*\)\s*80%,\s*transparent\)/);
  assert.match(view, /--panel:\s*color-mix\(in srgb,\s*var\(--op-panel[^;]*\)\s*84%,\s*transparent\)/);
  assert.match(view, /--panel-strong:\s*color-mix\(in srgb,\s*var\(--op-panel-strong[^;]*\)\s*90%,\s*transparent\)/);
  assert.match(view, /--menu-surface:\s*color-mix\(in srgb,\s*var\(--op-panel-strong[^;]*\)\s*96%,\s*#050607\)/);
  assert.match(view, /--control:\s*color-mix\(in srgb,\s*var\(--op-control[^;]*\)\s*88%,\s*transparent\)/);
  assert.match(view, /\.app\s*\{[\s\S]*background:[\s\S]*var\(--app-surface\)/);
  assert.match(view, /\.combo-menu\s*\{[\s\S]*background:\s*var\(--menu-surface\)/);
  assert.match(view, /\.toolbar\s*\{[\s\S]*background:\s*var\(--panel\)/);
  assert.match(view, /\.button,[\s\S]*\.input\s*\{[\s\S]*background:\s*var\(--control\)/);
  assert.doesNotMatch(view, /background:\s*#151719/);
});
