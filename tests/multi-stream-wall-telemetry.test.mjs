import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";
import vm from "node:vm";

const helperPath = resolve("plugins/multi-stream-wall/view/telemetry.js");

function loadTelemetry() {
  const code = readFileSync(helperPath, "utf8");
  const sandbox = { window: {}, globalThis: {} };
  sandbox.globalThis = sandbox.window;
  vm.runInNewContext(code, sandbox, { filename: helperPath });
  return sandbox.window.OpenPlayerTelemetry;
}

const text = {
  transportLatency: (value) => `RTCP ${value}`,
  frameLatency: (value) => `E2E ${value}`,
  unknown: "--",
};

test("formats native transport latency only when the host reports a finite value", () => {
  const telemetry = loadTelemetry();

  assert.equal(
    telemetry.formatTransportLatency({ transportLatencyMs: 42.4, transportLatencySource: "rtcp-rtp" }, text),
    "RTCP 42 ms",
  );
  assert.equal(telemetry.formatTransportLatency({ transportLatencyMs: null }, text), "");
  assert.equal(telemetry.formatTransportLatency({ transportLatencyMs: -1 }, text), "");
});

test("computes WebRTC frame latency only from frame callback capture metadata", () => {
  const telemetry = loadTelemetry();

  assert.equal(
    telemetry.formatWebRtcFrameLatency({ expectedDisplayTime: 1500.2, captureTime: 1488.6 }, text),
    "E2E 12 ms",
  );
  assert.equal(telemetry.formatWebRtcFrameLatency({ expectedDisplayTime: 1500.2 }, text), "");
  assert.equal(telemetry.formatWebRtcFrameLatency({ captureTime: 1488.6 }, text), "");
});
