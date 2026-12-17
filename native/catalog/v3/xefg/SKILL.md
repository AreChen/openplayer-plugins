---
name: openplayer-xefg
description: Inspect and change XeFG frame generation on Windows x64.
---

Call `status` with `{}` first and inspect `available` and `enabled`. This provider requires compatible hardware and the supported CUDA XeMFG runtime. Stop when unavailable. Use `set` with `{"enabled":true}` to enable or `{"enabled":false}` to disable. Verify the state and report runtime failures. Keep DLSS NR settings unchanged.
