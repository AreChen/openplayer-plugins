---
name: openplayer-dlssnr
description: Inspect and change DLSS NR neural rendering on Windows x64.
---

Call `status` with `{}` first. Check both `available` and `enabled`. DLSS NR requires supported NVIDIA hardware and the compatible NGX runtime. If unavailable, report the limitation and stop. To turn it on use `set` with `{"enabled":true}` and verify by calling `status` again. Disable with `false`. Keep frame generation settings unchanged.
