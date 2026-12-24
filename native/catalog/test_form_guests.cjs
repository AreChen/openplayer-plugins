// Exercise the packaged ABI. A same-stem API 2 module also passes a Wasm magic
// check, but it cannot render the form components in the API 3 packages.
const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");

function call(name, event = { type: "open" }, fields = {}, state = "", playback = null, locale) {
    const bytes = fs.readFileSync(path.join(process.argv[2], name + ".wasm"));
    const { exports } = new WebAssembly.Instance(new WebAssembly.Module(bytes));
    const message = Buffer.from(JSON.stringify({
        action: "open", chinese: true, locale, event, fields, state, preference: null, playback
    }));
    const ptr = exports.openplayer_view_buffer_v2(message.length);
    new Uint8Array(exports.memory.buffer).set(message, ptr);
    const response = exports.openplayer_view_event_v2(message.length);
    const offset = Number(response >> 32n);
    const length = Number(response & 0xffffffffn);
    assert(length > 0, name + " returned an empty response");
    return JSON.parse(Buffer.from(exports.memory.buffer, offset, length).toString());
}

const click = id => ({ type: "click", id });
const completed = text => ({ type: "completed", text });
const library = "media-library";
let page = call(library);
assert.equal(page.command.type, "catalog");
const feature = { id: "m123", title: "Example", description: "One\nTwo" };
page = call(library, completed(JSON.stringify({ total: 1, feature })), {}, page.state);
assert(page.components.some(c => c.type === "iconTabs" && c.items.length === 5));
assert(page.components.some(c => c.type === "search"));
page = call(library, click("search"), { query: " lbxx " }, page.state);
assert.equal(page.command.request.query.text, "lbxx");
assert.equal(page.command.request.query.section, "browse");
page = call(library, completed('{"total":0}'), {}, page.state);
assert(page.components.some(c => c.type === "search" && c.value === "lbxx"));
page = call(library, click("save"), { season: "invalid", summary: "One\nTwo" }, page.state);
assert.equal(page.components[0].type, "fieldError");

let iptv = call("iptv", completed("#EXTM3U\n#EXTINF:-1,News\nhttps://host.invalid/example"));
assert(iptv.components.some(c => c.type === "search" && c.submit === "search" && c.clear === "clear"));
iptv = call("iptv", click("search"), { query: "Not found" }, iptv.state);
assert(!iptv.components.some(c => c.type === "row"));
iptv = call("iptv", click("clear"), { query: "Not found" }, iptv.state);
assert(iptv.components.some(c => c.type === "row" && c.label === "News"));

let wall = call("multi-stream-wall");
wall = call("multi-stream-wall", click("network"), {}, wall.state);
assert(wall.components.some(c => c.type === "textArea"));
wall = call("multi-stream-wall", click("add"), {
    sources: "https://a.invalid/foo\nrtsp://b.invalid/bar"
}, wall.state);
assert.equal(wall.command.command.urls.length, 2);

const media = { loaded: true, paused: true, positionMs: 0, durationMs: 8000, subtitleScale: 1 };
const submit = end => call("segment-export", click("export"), {
    start: "2.0", end, videoExport: "true"
}, "", media);
const rejected = submit("1");
assert(!rejected.command);
assert(rejected.components.some(c => c.type === "timeRange" && c.minimumMs === 100));
assert(rejected.components.some(c => c.type === "actionBar"));
const accepted = submit("2.1");
assert.equal(accepted.command.startMs, 2000);
assert.equal(accepted.command.endMs, 2100);
console.log("Verified all four SDK 3.5 form guests.");

// Only the new catalog opts in to the locale field and refresh event.
const manifest = JSON.parse(fs.readFileSync(path.join(process.argv[2], "iptv.opplugin.json")));
if (manifest.actions[0].command.view.localized) {
    const refresh = { type: "languageChanged" };
    const draft = { sources: "rtsp://host.invalid/test" };
    const sources = call("multi-stream-wall", click("network"));
    const layout = call("multi-stream-wall", click("layout"), draft, sources.state);
    const range = { start: "1.001", end: "4.0" };
    const locales = ["en-US", "zh-CN", "zh-Hant", "ja-JP", "ko-KR", "es-ES", "pt-BR", "fr-FR", "de-DE"];
    const matched = [
        ["Load list", "Sources", "Mark in"],
        ["加载频道", "播放源", "标记起点"],
        ["載入清單", "播放來源", "標記起點"],
        ["リストを読み込む", "ソース", "開始点を設定"],
        ["목록 불러오기", "소스", "시작점 지정"],
        ["Cargar lista", "Fuentes", "Marcar inicio"],
        ["Carregar lista", "Fontes", "Marcar início"],
        ["Charger la liste", "Sources", "Marquer le début"],
        ["Liste laden", "Quellen", "Anfang setzen"]
    ];
    const home = ["Home", "首页", "首頁", "ホーム", "홈", "Inicio", "Início", "Accueil", "Startseite"];
    for (const [i, locale] of locales.entries()) {
        const read = call(library, refresh, {}, "", null, locale);
        assert.equal(read.command.request.action.op, "read");
        const result = call(library, completed(JSON.stringify({total: 1, feature})), {}, read.state, null, locale);
        assert.equal(result.components.find(c => c.type === "iconTabs").items[0].label, home[i]);
        assert(!result.save && !result.command, locale);
        const channels = call("iptv", refresh, { query: "News" }, iptv.state, null, locale);
        const grid = call("multi-stream-wall", refresh, draft, layout.state, null, locale);
        const video = call("segment-export", refresh, range, "mkv", media, locale);
        for (const result of [channels, grid, video]) {
            assert(!result.command && !result.save, locale);
        }
        assert.equal(channels.state, iptv.state);
        assert.equal(channels.components.find(c => c.id === "query").value, "News");
        assert.equal(channels.components.find(c => c.id === "load").label, matched[i][0]);
        assert.equal(grid.state, layout.state);
        const tabs = grid.components.find(c => c.type === "iconTabs");
        assert.equal(tabs.active, 1);
        assert.equal(tabs.items[0].label, matched[i][1]);
        assert.equal(video.state, "mkv");
        assert.equal(video.components.find(c => c.id === "mark-start").label, matched[i][2]);
        assert.deepEqual(video.components.filter(c => c.type === "input").map(c => c.value), ["1.001", "4.0"]);
    }
    console.log("Verified language changes in Media Library, IPTV, multi-stream wall and export for all nine locales.");
}
