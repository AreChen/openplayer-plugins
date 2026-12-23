---
name: openplayer-capture-tools
description: Save a source or enhanced screenshot and start or stop recording in OpenPlayer.
---

Check the active media and recording state. Use `screenshot` with `{}` for the user's current settings. To request the rendered video with subtitles use `{"source":"enhanced","subtitles":true}`. No player controls are included. A saved screenshot is a local file. Use a separate authorized frame read when a preview is requested.

Start only on an explicit recording request. Call `start` with `{}` or use a per-call override such as `{"source":"automatic","maxFps":60}`. Automatic follows active effects. Enhanced recording requires a working output provider and system FFmpeg. The optional cap accepts 1–240 and only drops frames. Original uses the source recording path and can preserve encoded packets. Source recording keeps source subtitle streams when the container permits.

If an effect cannot supply its frames, report the limitation. Never change to original without the user's request. Check recording state after start. Use `stop` with `{}` for this plugin's recording. The result `{"ok":true}` acknowledges the request. Wait for finalization and verify the saved result before claiming success. Do not share media without separate consent.
