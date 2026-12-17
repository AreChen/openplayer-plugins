---
name: openplayer-capture-tools
description: Save a screenshot or start and stop recording with OpenPlayer capture settings.
---

Check the current media, destination and recording state. `screenshot` takes `{}` and writes a file. For a preview use a separately authorized frame read. Use `start` with `{}` only for explicit recording requests and verify recording actually began. `stop` with `{}` finishes an active recording. Wait for completion or cancellation before reporting a saved result. Do not share captured media without separate consent.
