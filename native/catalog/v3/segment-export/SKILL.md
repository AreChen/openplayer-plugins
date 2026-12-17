---
name: openplayer-segment-export
description: Export a user-selected time range to the configured capture folder.
---

Confirm the current file, destination, format and requested time range. For 10 through 18 seconds, call `export` with `{"startMs":10000,"endMs":18000}`. Require a nonnegative start and a later end within the current media. Monitor the job until completion, cancellation or failure. Before retrying, check whether the file was already written. Sharing exported media requires a separate decision.
