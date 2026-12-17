---
name: openplayer-multi-stream-wall
description: Arrange live streams in a wall and choose the audible tile.
---

Pass `open` a `streams` array from a trusted, authorized source and a zero-based `audioIndex`. For a 2×2 view, get four ordered results from `iptv.search-many` and pass them unchanged with `audioIndex` 0. Stop if a stream is missing. Check that all four started and only one is audible. To listen to tile three call `focus` with `{"audioIndex":2}` and verify the new selection. Never expose signed URLs in a report.
