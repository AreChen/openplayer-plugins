(function attachOpenPlayerTelemetry(global) {
  "use strict";

  function finiteNonNegative(value) {
    return typeof value === "number" && Number.isFinite(value) && value >= 0;
  }

  function formatMilliseconds(value, unknownText) {
    if (!finiteNonNegative(value)) {
      return unknownText || "--";
    }
    return `${Math.round(value)} ms`;
  }

  function formatTransportLatency(snapshot, text) {
    if (!snapshot || !finiteNonNegative(snapshot.transportLatencyMs)) {
      return "";
    }
    if (!text || typeof text.transportLatency !== "function") {
      return "";
    }
    return text.transportLatency(formatMilliseconds(snapshot.transportLatencyMs, text.unknown));
  }

  function webRtcFrameLatencyMs(metadata) {
    if (
      !metadata ||
      !finiteNonNegative(metadata.expectedDisplayTime) ||
      !finiteNonNegative(metadata.captureTime) ||
      metadata.expectedDisplayTime < metadata.captureTime
    ) {
      return null;
    }
    return metadata.expectedDisplayTime - metadata.captureTime;
  }

  function formatWebRtcFrameLatency(metadata, text) {
    const latencyMs = webRtcFrameLatencyMs(metadata);
    if (!finiteNonNegative(latencyMs) || !text || typeof text.frameLatency !== "function") {
      return "";
    }
    return text.frameLatency(formatMilliseconds(latencyMs, text.unknown));
  }

  global.OpenPlayerTelemetry = Object.freeze({
    formatMilliseconds,
    formatTransportLatency,
    formatWebRtcFrameLatency,
    webRtcFrameLatencyMs,
  });
})(typeof window !== "undefined" ? window : globalThis);
