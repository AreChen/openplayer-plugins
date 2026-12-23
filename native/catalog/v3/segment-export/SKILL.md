---
name: openplayer-segment-export
description: Export a video or interval as MP4, MKV, GIF or animated WebP.
---

Use `export` only for an explicit user request. Check that the current video is the intended input and seekable. Never pass a path, raw URL, credentials or encoder flags. Output goes to the user's capture folder. An empty input selects the entire current video. For a clip from 10 to 18 seconds use `{"startMs":10000,"endMs":18000}`. The interval must be at least 100 ms. By default this transcodes the original video. For an explicit enhanced export on Windows pass `"enhanced":true`. Start with the desired NR and/or texture interpolation provider active. The job snapshots their settings, processes SDR frames offline and preserves the source timestamps. Omit `fps` to retain generated frames. XeMFG cannot supply them. If enhancement fails, explain the failure and do not retry with the original unless requested.

For a non-seekable stream, use the live controls in the player. The user can enable an in-memory buffer, refresh available ranges, save up to 30 seconds as a keyframe-aligned MKV or record from now. Do not send a live timestamp to the seekable-video export tool.

For a silent animation use `{"format":"webp","startMs":1000,"endMs":4000,"width":320,"fps":12,"quality":75,"loopCount":0}`. Zero loops repeats indefinitely. Use `gif` for GIF. Set `maxBytes` for a hard size limit. A clip that cannot meet the limit fails. Use `{"format":"mkv","codec":"hevc","audio":"all","subtitles":"all","chapters":true}` for a full movie. The other codecs are `h264` and `av1`. Use `none` to omit audio or subtitles. Text subtitle burn-in uses a zero-based `burnSubtitle` track index.

A successful submission returns a `jobId`. It only confirms acceptance. Use `queue` with that ID, for example `{"jobId":1}`, to check progress. Report completion only when the state is `saved`. On explicit request, pass `action` as `pause`, `resume`, `cancel`, `retry` or `first` with the same job ID. A held job is waiting for manual resume. Pending local tasks reopen held after restart. Network and private jobs stay in memory. Do not assume that an ID from an earlier session still identifies a live task.

Default priority is `playback`. Other choices are `balanced` and `export`. Only specify `nvencDevice` when the user explicitly requests a known NVENC adapter ordinal. It disables encoder fallback. Never combine device selection with software or animated formats.

Before retrying, check whether the file already exists. Do not upload the result without permission.
