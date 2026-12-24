---
name: openplayer-ai-subtitles
description: Transcribe local audio, translate or export subtitles, and return authorized timed segments.
---

Check service availability, the current media and the authorized language pair. On supported Windows x64, Linux and macOS setups, call `recognize` with `{}` for local transcription after confirming audio access. If the local model is unavailable, stop. For `translate` with `{"language":"zh-CN"}`, disclose that subtitle text can go to the configured external provider and get sharing consent first. Never request an API key through the tool.

Call `segments` with `{}` only for authorized consumers of `subtitles.segments` version 1.0.0. Preserve `startMs`, `endMs` and `text` and flag incomplete coverage. For a file use `export` with `{}` after confirming the destination and permission. Track asynchronous jobs to completion, including cancellation.
