<p align="center">
  <a href="https://github.com/AreChen/OpenPlayer"><img src="docs/assets/readme/openplayer-orbit.webp" alt="OpenPlayer" width="100%"></a>
</p>

<h1 align="center">OpenPlayer Plugins</h1>

<p align="center">
  <strong>Official plugins for OpenPlayer. Add a media library, live captions or GPU video processing to your player.</strong>
</p>

<p align="center">
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/v/release/AreChen/openplayer-plugins?sort=semver&amp;display_name=tag&amp;label=release&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=github&amp;logoColor=white" alt="Release"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/downloads/AreChen/openplayer-plugins/total?label=downloads&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Downloads"></a>
  <a href="#stars"><img src="https://img.shields.io/github/stars/AreChen/openplayer-plugins?label=stars&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Stars"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/AreChen/openplayer-plugins/release.yml?branch=main&amp;label=CI&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=githubactions&amp;logoColor=white" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-7753B7?style=flat-square&amp;labelColor=302B3D" alt="MIT"></a>
</p>

<p align="center">
  <a href="#install"><img src="https://img.shields.io/badge/Install_plugins-7652C5?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="Install plugins"></a>
  <a href="https://github.com/AreChen/OpenPlayer"><img src="https://img.shields.io/badge/OpenPlayer-292436?style=for-the-badge&amp;logo=homepage&amp;logoColor=white" alt="OpenPlayer"></a>
  <a href="https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md"><img src="https://img.shields.io/badge/SDK-292436?style=for-the-badge&amp;logo=readthedocs&amp;logoColor=white" alt="SDK"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/issues"><img src="https://img.shields.io/badge/Issues-292436?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="Issues"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/%E2%9C%93_English-7753C5?style=flat" alt="✓ English" height="24">
  <a href="README.zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-494458?style=flat" alt="简体中文" height="24"></a>
  <a href="docs/readme/zh-Hant.md"><img src="https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-494458?style=flat" alt="繁體中文" height="24"></a>
  <a href="docs/readme/ja-JP.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-494458?style=flat" alt="日本語" height="24"></a>
  <a href="docs/readme/ko-KR.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-494458?style=flat" alt="한국어" height="24"></a>
  <a href="docs/readme/es-ES.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-494458?style=flat" alt="Español" height="24"></a>
  <a href="docs/readme/pt-BR.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs_%28Brasil%29-494458?style=flat" alt="Português (Brasil)" height="24"></a>
  <a href="docs/readme/fr-FR.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-494458?style=flat" alt="Français" height="24"></a>
  <a href="docs/readme/de-DE.md"><img src="https://img.shields.io/badge/Deutsch-494458?style=flat" alt="Deutsch" height="24"></a>
</p>

<a name="install"></a>

## Install plugins

Open **Settings → Plugins → Discover**, select a plugin and review its permissions. New installations start enabled. The catalog filters by platform and architecture.

You can also drop a trusted `.opplugin` file into the player or Settings and confirm the preview. Plugins ship separately from the player.

[OpenPlayer](https://github.com/AreChen/OpenPlayer/releases/latest) · [.opplugin](https://github.com/AreChen/openplayer-plugins/releases/latest) · [Package guide](native/README.md)

## Plugin catalog

These 11 plugins require **OpenPlayer 3.6.0 or later**. **All** covers Windows x64, macOS on Intel and Apple silicon, and Linux x64 and ARM64. The Linux ARM64 entry describes plugin support. Official Linux player downloads are x64. Select a plugin name for its Skill.

| Plugin | What you can do | Platform & requirements | AI tool example |
| --- | --- | --- | --- |
| [Media Library](native/media-library/skills/media-library/SKILL.md) | Index approved folders and connected libraries, find films and episodes, correct TMDB matches and resume playback. | All | `search` |
| [Network Stream](native/catalog/v3/network-stream/SKILL.md) | Open and play media from a network URL. | All | `open` |
| [IPTV](native/catalog/v3/iptv/SKILL.md) | Load an M3U list, browse groups and switch live streams. | All<br>M3U | `search` |
| [Multi-Stream Wall](native/catalog/v3/multi-stream-wall/SKILL.md) | Watch up to 16 local videos and live streams. Select an audio source or synchronize local playback. | All | `focus` |
| [AI Subtitles](native/catalog/v3/ai-subtitles/SKILL.md) | Transcribe audio on your device, translate subtitle text using Responses and export bilingual SRT files. | All<br>Speech model | `recognize` |
| [Subtitle Typography](native/catalog/v3/subtitle-typography/SKILL.md) | Adjust fonts, colors, position and styling from the Tracks & Subtitles panel. | All | `scale` |
| [Capture Tools](native/catalog/v3/capture-tools/SKILL.md) | Save video frames and record the current media with a choice of container and video codec. | All | `screenshot` |
| [Video Export](native/catalog/v3/segment-export/SKILL.md) | Export a whole video or range as MP4, MKV, GIF or animated WebP. | All<br>FFmpeg | `export` |
| [LSFG4](native/gpu/lsfg4/skills/lsfg4/SKILL.md) | Interpolate SDR video using LSFG4-VK and your installed Lossless Scaling build 27515791. | Windows x64<br>Vulkan + Lossless Scaling | `set` |
| [XeFG](native/catalog/v3/xefg/SKILL.md) | Adjust CUDA XeMFG frame generation and its multiplier on Windows x64. | Windows x64<br>CUDA + XeMFG | `set` |
| [DLSS NR](native/catalog/v3/dlssnr/SKILL.md) | Adjust DLSS Neural Rendering and compare its output with the source frame. | Windows x64<br>NVIDIA RTX + NGX | `set` |

Local speech recognition uses CPU or CUDA on Windows, CPU or Metal on macOS, and CPU on Linux. Download the model separately. GPU effects need compatible hardware and the indicated runtimes.

## AI assistants

AI access is off by default. In **Settings → AI access**, enable access and choose Codex, Claude Code, OpenCode or Pi. Pi needs a compatible MCP adapter.

> Read this episode’s subtitles and give me a summary with timestamps.

> Increase the subtitle size to 125% for this video.

Each plugin provides a Skill and callable tools. Select the tools for the active plugin with `plugin_list` and invoke them with `plugin_call`.

Connected assistants can access local media and history. Your client may send content to a cloud model. [MCP & Agent Skills](https://github.com/AreChen/OpenPlayer/blob/main/docs/architecture/control-3.md)

## Themes and icons

OpenPlayer 3.7 supports four palettes (Midnight Blue, OLED Black, Arctic White and Lavender) and two icon packs (Fine Outline and Soft Rounded). Install them individually through the Themes category. To customize or share a copy, open **Settings → Appearance → Theme Designer**. These packages contain only data and artwork. See the [theme format](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md#static-themes-and-icon-packs-37) and [catalog generator](native/catalog/themes.py).

## Development

Start from a manifest in `native/`. Declare supported platforms, permissions and AI capabilities, then test the package in an isolated player profile.

[Rust SDK 3](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md) · [Plugin CLI](https://github.com/AreChen/OpenPlayer/tree/main/tools/plugin-cli) · [Build guide](native/README.md) · [GPU](native/gpu/README.md) · [Issues](https://github.com/AreChen/openplayer-plugins/issues)

## Contributors

<a href="https://github.com/AreChen/openplayer-plugins/graphs/contributors"><img src="https://contrib.rocks/image?repo=AreChen/openplayer-plugins" alt="Contributors"></a>

[All contributors](https://github.com/AreChen/openplayer-plugins/graphs/contributors) · [Help translate](native/catalog/locales) · [contrib.rocks](https://contrib.rocks/)

<a name="stars"></a>

## Star history

<a href="https://www.star-history.com/?repos=AreChen%2Fopenplayer-plugins&amp;type=date&amp;legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left&amp;theme=dark">
    <img src="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left" width="720" alt="Star history · AreChen/openplayer-plugins">
  </picture>
</a>

## License

[MIT](LICENSE)
