---
name: openplayer-iptv
description: Search an authorized IPTV playlist and play a channel or prepare inputs for a multi-stream wall.
---

Use `search` with `{"query":"News","limit":4}` to find matching streams in the current list. Never print signed URLs or playlist credentials. Use `open` with the selected `url` only when the user requests playback.

For four channels call `search-many` with `{"queries":["News","Sports","Music","Weather"]}`. Require one available stream per query, in order. Stop on a missing result and ask for a replacement. Pass the returned `streams` array to the authorized `wall.open` provider with `audioIndex` set to 0 for the first tile. Never start a partial wall. Inspect the resulting sessions before reporting success.
