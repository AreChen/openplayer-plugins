// Exercise the packaged ABI. A same-stem API 2 module also passes a Wasm magic
// check, but it cannot render the form components in the API 3 packages.
const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");

function call(name, event = { type: "open" }, fields = {}, state = "", playback = null) {
    const bytes = fs.readFileSync(path.join(process.argv[2], name + ".wasm"));
    const { exports } = new WebAssembly.Instance(new WebAssembly.Module(bytes));
    const message = Buffer.from(JSON.stringify({
        action: "open", chinese: true, event, fields, state, preference: null, playback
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
