---
name: openplayer-lsfg4
description: Check or change LSFG4-VK frame generation in OpenPlayer on Windows.
---

Call `status` with {}. A result of {"available":true,"enabled":false} means the video is eligible. The plugin checks the installed Lossless Scaling build and Vulkan device at startup. Use `set` with {"enabled":true,"factor":3} for 3× or choose 2 or 4. Use {"enabled":false} to stop. A pending start is not confirmation. Check status again for {"available":true,"enabled":true}. Report failures and never download or upload Lossless.dll. Switching providers stops the previous interpolator.
