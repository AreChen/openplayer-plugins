(function attachOpenPlayerIptv(global) {
  "use strict";

  const RAW_BASE = "https://raw.githubusercontent.com/best-fan/iptv-sources/main";
  const JSDELIVR_BASE = "https://cdn.jsdelivr.net/gh/best-fan/iptv-sources@main";
  const CACHE_CHUNK_TARGET_BYTES = 48 * 1024;
  const DEFAULT_SOURCE_ID = "all-status";
  const ALL_GROUP_LABEL = "全部";

  const SOURCE_CATALOG = Object.freeze([
    sourceDefinition(DEFAULT_SOURCE_ID, "All channels with status", "全部频道（含状态）", "cn_all_status.m3u8"),
    sourceDefinition("all", "All channels", "全部频道", "cn_all.m3u8"),
    sourceDefinition("cctv-status", "CCTV with status", "央视（含状态）", "cn_cctv_status.m3u8"),
    sourceDefinition("province-status", "Satellite channels with status", "卫视（含状态）", "cn_province_status.m3u8"),
    sourceDefinition("pay-status", "Premium channels with status", "付费频道（含状态）", "cn_pay_status.m3u8"),
  ]);

  function sourceDefinition(id, name, nameZh, file) {
    const url = `${RAW_BASE}/${file}`;
    return Object.freeze({
      id,
      name,
      nameZh,
      file,
      url,
      urls: Object.freeze([url, `${JSDELIVR_BASE}/${file}`]),
    });
  }

  function parseM3uPlaylist(text, options) {
    const sourceId = options && typeof options.sourceId === "string" ? options.sourceId : DEFAULT_SOURCE_ID;
    const lines = String(text || "")
      .replace(/^\uFEFF/, "")
      .split(/\r?\n/)
      .map((line) => line.trim());
    const playlistTitle = parseHeaderValue(lines, "#PLAYLIST:") || "";
    const generatedAt = parseHeaderValue(lines, "#DATE:") || "";
    const channelsByKey = new Map();
    let pending = null;
    let order = 0;

    for (const line of lines) {
      if (!line) {
        continue;
      }
      if (line.startsWith("#EXTINF:")) {
        pending = parseExtinf(line);
        continue;
      }
      if (line.startsWith("#")) {
        continue;
      }
      if (!pending || !isStreamUrl(line)) {
        pending = null;
        continue;
      }

      const baseName = channelBaseName(pending.attributes["tvg-name"] || pending.title);
      const displayName = baseName || pending.title || line;
      const key = channelKey(displayName);
      const stream = {
        id: `${key}-${stableHash(line)}`,
        label: pending.title || displayName,
        url: line,
        sourceId,
        quality: parseQuality(pending.attributes["tvg-name"]),
        status: parseStatus(pending.attributes["tvg-name"]),
        responseTimeMs: parseResponseTime(pending.attributes["response-time"]),
        host: streamHost(line),
        order: order++,
      };

      let channel = channelsByKey.get(key);
      if (!channel) {
        channel = {
          id: key,
          name: displayName,
          group: pending.attributes["group-title"] || "未分组",
          logoUrl: pending.attributes["tvg-logo"] || "",
          streams: [],
          streamUrls: new Set(),
          order: channelOrder(displayName, order),
        };
        channelsByKey.set(key, channel);
      }

      if (!channel.logoUrl && pending.attributes["tvg-logo"]) {
        channel.logoUrl = pending.attributes["tvg-logo"];
      }
      if (!channel.group && pending.attributes["group-title"]) {
        channel.group = pending.attributes["group-title"];
      }
      if (!channel.streamUrls.has(stream.url)) {
        channel.streamUrls.add(stream.url);
        channel.streams.push(stream);
      }
      pending = null;
    }

    const channels = Array.from(channelsByKey.values()).map((channel) => {
      const streams = channel.streams.slice().sort(compareStreams);
      return {
        id: channel.id,
        name: channel.name,
        group: channel.group,
        logoUrl: channel.logoUrl,
        sourceCount: streams.length,
        streams,
        order: channel.order,
      };
    });

    channels.sort(compareChannels);
    return {
      playlistTitle,
      generatedAt,
      sourceId,
      channelCount: channels.length,
      streamCount: channels.reduce((total, channel) => total + channel.streams.length, 0),
      groups: channelGroups(channels),
      channels,
    };
  }

  function parseHeaderValue(lines, prefix) {
    const line = lines.find((candidate) => candidate.toUpperCase().startsWith(prefix.toUpperCase()));
    if (!line) {
      return "";
    }
    return line.slice(prefix.length).trim();
  }

  function parseExtinf(line) {
    const commaIndex = line.indexOf(",");
    const metadata = commaIndex >= 0 ? line.slice(0, commaIndex) : line;
    const title = commaIndex >= 0 ? line.slice(commaIndex + 1).trim() : "";
    return {
      title,
      attributes: parseAttributes(metadata),
    };
  }

  function parseAttributes(text) {
    const attributes = {};
    const pattern = /([A-Za-z0-9_-]+)=("[^"]*"|'[^']*'|[^\s"]+)/g;
    let match = pattern.exec(text);
    while (match) {
      const rawValue = match[2] || "";
      attributes[match[1]] = unquote(rawValue.trim());
      match = pattern.exec(text);
    }
    return attributes;
  }

  function unquote(value) {
    if (
      (value.startsWith("\"") && value.endsWith("\"")) ||
      (value.startsWith("'") && value.endsWith("'"))
    ) {
      return value.slice(1, -1);
    }
    return value;
  }

  function channelBaseName(value) {
    return String(value || "")
      .replace(/\[[^\]]+\]/g, "")
      .replace(/\s+/g, " ")
      .trim();
  }

  function channelKey(value) {
    const normalized = channelBaseName(value)
      .toLowerCase()
      .replace(/[\s_\-.·:：]+/g, "")
      .trim();
    return normalized || `channel-${stableHash(String(value || ""))}`;
  }

  function channelOrder(name, fallback) {
    const cctvMatch = /^cctv[-_\s]?(\d+)/i.exec(String(name || ""));
    if (cctvMatch) {
      return Number(cctvMatch[1]);
    }
    return fallback + 1000;
  }

  function parseQuality(value) {
    const match = /\[(\d{3,4})\]/.exec(String(value || ""));
    return match ? Number(match[1]) : null;
  }

  function parseStatus(value) {
    const tokens = Array.from(String(value || "").matchAll(/\[([A-Za-z]+)\]/g)).map((match) => match[1]);
    return tokens.length ? tokens[tokens.length - 1] : "";
  }

  function parseResponseTime(value) {
    const match = /^(\d+(?:\.\d+)?)\s*ms$/i.exec(String(value || "").trim());
    return match ? Number(match[1]) : null;
  }

  function streamHost(value) {
    try {
      return new URL(value).host;
    } catch {
      return "";
    }
  }

  function isStreamUrl(value) {
    return /^(https?|rtmps?|rtsp):\/\//i.test(String(value || ""));
  }

  function stableHash(value) {
    let hash = 5381;
    for (let index = 0; index < value.length; index += 1) {
      hash = ((hash << 5) + hash + value.charCodeAt(index)) >>> 0;
    }
    return hash.toString(36);
  }

  function compareStreams(left, right) {
    const leftQuality = Number.isFinite(left.quality) ? left.quality : -1;
    const rightQuality = Number.isFinite(right.quality) ? right.quality : -1;
    if (leftQuality !== rightQuality) {
      return rightQuality - leftQuality;
    }
    const leftResponse = Number.isFinite(left.responseTimeMs) ? left.responseTimeMs : Number.POSITIVE_INFINITY;
    const rightResponse = Number.isFinite(right.responseTimeMs) ? right.responseTimeMs : Number.POSITIVE_INFINITY;
    if (leftResponse !== rightResponse) {
      return leftResponse - rightResponse;
    }
    return left.order - right.order;
  }

  function compareChannels(left, right) {
    if (left.order !== right.order) {
      return left.order - right.order;
    }
    return left.name.localeCompare(right.name, "zh-Hans-CN", { numeric: true });
  }

  function channelGroups(channels) {
    const groups = Array.from(new Set(channels.map((channel) => channel.group).filter(Boolean)));
    return [ALL_GROUP_LABEL, ...groups.sort((left, right) => left.localeCompare(right, "zh-Hans-CN"))];
  }

  function filterChannels(channels, options) {
    const query = normalizeSearch(options && options.query);
    const group = options && typeof options.group === "string" ? options.group : ALL_GROUP_LABEL;
    return channels.filter((channel) => {
      if (group && group !== ALL_GROUP_LABEL && channel.group !== group) {
        return false;
      }
      if (!query) {
        return true;
      }
      return normalizeSearch(`${channel.name} ${channel.group} ${channel.streams.map((stream) => stream.label).join(" ")}`).includes(query);
    });
  }

  function normalizeSearch(value) {
    return String(value || "")
      .toLowerCase()
      .replace(/[\s_\-.·:：]+/g, "")
      .trim();
  }

  function streamLoadOptions(url) {
    if (/^https?:\/\/.*\.m3u8(?:[?#].*)?$/i.test(String(url || ""))) {
      return {
        demuxer: "+lavf",
        "demuxer-lavf-format": "hls",
      };
    }
    return {};
  }

  function sourceById(sourceId) {
    return SOURCE_CATALOG.find((source) => source.id === sourceId) || SOURCE_CATALOG[0];
  }

  function sourceRequestUrls(source) {
    if (source && Array.isArray(source.urls) && source.urls.length) {
      return source.urls.filter((url) => typeof url === "string" && /^https?:\/\//i.test(url));
    }
    return source && typeof source.url === "string" ? [source.url] : [];
  }

  function localizedSourceName(source, locale) {
    if (String(locale || "").toLowerCase().startsWith("zh")) {
      return source.nameZh || source.name;
    }
    return source.name;
  }

  function compactPlaylistState(result) {
    return {
      sourceId: String(result && result.sourceId ? result.sourceId : ""),
      sourceName: String(result && result.sourceName ? result.sourceName : ""),
      sourceUrl: String(result && result.sourceUrl ? result.sourceUrl : ""),
      playlistTitle: String(result && result.playlistTitle ? result.playlistTitle : ""),
      generatedAt: String(result && result.generatedAt ? result.generatedAt : ""),
      fetchedAt: String(result && result.fetchedAt ? result.fetchedAt : ""),
      channelCount: Number.isFinite(result && result.channelCount) ? result.channelCount : 0,
      streamCount: Number.isFinite(result && result.streamCount) ? result.streamCount : 0,
    };
  }

  function buildPlaylistCache(result, details) {
    const value = {
      ...result,
      sourceName: String(details && details.sourceName ? details.sourceName : ""),
      sourceUrl: String(details && details.sourceUrl ? details.sourceUrl : ""),
      fetchedAt: String(details && details.fetchedAt ? details.fetchedAt : ""),
    };
    const chunks = splitStorageString(JSON.stringify(value));
    return {
      meta: {
        ...compactPlaylistState(value),
        cacheVersion: 1,
        chunkCount: chunks.length,
      },
      chunks,
    };
  }

  function restorePlaylistCache(meta, chunks) {
    if (!meta || !Array.isArray(chunks) || !Number.isInteger(meta.chunkCount) || meta.chunkCount !== chunks.length) {
      return null;
    }
    try {
      const value = JSON.parse(chunks.join(""));
      if (!value || !Array.isArray(value.channels)) {
        return null;
      }
      return value;
    } catch {
      return null;
    }
  }

  function splitStorageString(value, maxEncodedBytes) {
    const limit = Number.isFinite(maxEncodedBytes) ? maxEncodedBytes : CACHE_CHUNK_TARGET_BYTES;
    const chunks = [];
    let current = "";
    let currentBytes = jsonStringStorageBytes("");
    for (const char of Array.from(String(value || ""))) {
      const charBytes = jsonEscapedCharBytes(char);
      if (current && currentBytes + charBytes > limit) {
        chunks.push(current);
        current = "";
        currentBytes = jsonStringStorageBytes("");
      }
      current += char;
      currentBytes += charBytes;
    }
    chunks.push(current);
    return chunks;
  }

  function jsonStringStorageBytes(value) {
    let total = 2;
    for (const char of Array.from(String(value || ""))) {
      total += jsonEscapedCharBytes(char);
    }
    return total;
  }

  function jsonEscapedCharBytes(char) {
    const codePoint = char.codePointAt(0) || 0;
    if (char === "\"" || char === "\\") {
      return 2;
    }
    if (codePoint <= 0x1f) {
      return 6;
    }
    if (codePoint <= 0x7f) {
      return 1;
    }
    if (codePoint <= 0x7ff) {
      return 2;
    }
    if (codePoint <= 0xffff) {
      return 3;
    }
    return 4;
  }

  function logoCandidates(url) {
    const value = String(url || "").trim();
    if (!/^https:\/\//i.test(value)) {
      return [];
    }
    const giteeMatch = /^https:\/\/gitee\.com\/([^/]+)\/([^/]+)\/raw\/([^/]+)\/(.+)$/i.exec(value);
    if (giteeMatch) {
      const [, owner, repo, branch, filePath] = giteeMatch;
      return Array.from(new Set([
        `https://cdn.jsdelivr.net/gh/${owner}/${repo}@${branch}/${filePath}`,
        `https://raw.githubusercontent.com/${owner}/${repo}/${branch}/${filePath}`,
        value,
      ]));
    }
    return [value];
  }

  global.OpenPlayerIptv = Object.freeze({
    ALL_GROUP_LABEL,
    DEFAULT_SOURCE_ID,
    SOURCE_CATALOG,
    buildPlaylistCache,
    compactPlaylistState,
    filterChannels,
    logoCandidates,
    localizedSourceName,
    parseAttributes,
    parseM3uPlaylist,
    restorePlaylistCache,
    sourceById,
    sourceRequestUrls,
    streamLoadOptions,
  });
})(typeof window !== "undefined" ? window : globalThis);
