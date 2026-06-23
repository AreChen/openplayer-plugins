# IPTV Channel Switcher

Official OpenPlayer plugin for browsing and playing TV-style IPTV channel lists
from [best-fan/iptv-sources](https://github.com/best-fan/iptv-sources).

## Features

- Loads the current best-fan M3U8 playlists through OpenPlayer's validated
  plugin network request API, retrying the GitHub raw URL and a jsDelivr mirror.
- Uses `cn_all_status.m3u8` by default, with source switching for all, CCTV,
  satellite, and premium channel playlists.
- Parses channel name, group, logo URL, response time, quality tags, and stream
  URL from M3U8 `#EXTINF` entries, with proxied base64 logos plus GitHub and
  jsDelivr fallbacks.
- Groups duplicate channel entries so one TV channel can expose multiple stream
  sources.
- Lets users search channels, filter by group, switch sources for the selected
  channel, and open the selected stream in OpenPlayer.
- Applies safe mpv HLS demuxer load options for HTTP(S) `.m3u8` streams.
- Caches the last fetched playlist and the user's selected source/channel in
  OpenPlayer plugin storage using bounded chunks.
- Exposes a Plugins settings slider for the right-side panel opacity.
- Supports localized labels in English and Chinese.

## Build

Run from the repository root:

```powershell
npm run build
```

The package is written to:

```text
dist/IPTVChannelSwitcher_1.6.0.opplugin
```

## Install

Open OpenPlayer's Plugins settings page and install the `.opplugin` package, or
drag the package into the player window.

## Notes

The upstream playlist is maintained by best-fan/iptv-sources and may change or
contain unavailable streams. Use the refresh button to pull the latest playlist
and switch to another source when a stream fails. The plugin stores playlists in
bounded chunks so it can render cached channels without pulling the upstream
source every time the view opens.
