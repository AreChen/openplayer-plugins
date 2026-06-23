import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";

function read(path) {
  return readFileSync(resolve(path), "utf8");
}

const hostDocsUrl = "https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/README.md";
const hostGuideUrl = "https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/sdk-1.6-developer-guide.md";

test("repository and SDK documentation link to the authoritative host plugin docs", () => {
  const readme = read("README.md");
  const readmeZh = read("README.zh-CN.md");
  const sdkReadme = read("packages/sdk/README.md");

  for (const doc of [readme, readmeZh, sdkReadme]) {
    assert.match(doc, new RegExp(hostDocsUrl.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")), "documentation should link to host plugin overview");
    assert.match(doc, new RegExp(hostGuideUrl.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")), "documentation should link to host SDK developer guide");
    assert.match(doc, /op-\*|\.op-view|标准.*\.op-\*/s, "documentation should point plugin authors toward standardized UI classes");
    assert.match(doc, /contributes\.storage|storage lifecycle|存储.*生命周期/s, "documentation should point plugin authors toward storage lifecycle rules");
  }
});
