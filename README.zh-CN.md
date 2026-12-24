<p align="center">
  <a href="https://github.com/AreChen/OpenPlayer"><img src="docs/assets/readme/openplayer-orbit.webp" alt="OpenPlayer" width="100%"></a>
</p>

<h1 align="center">OpenPlayer Plugins</h1>

<p align="center">
  <strong>OpenPlayer 官方插件。按需添加媒体库、实时字幕和 GPU 画质增强。</strong>
</p>

<p align="center">
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/v/release/AreChen/openplayer-plugins?sort=semver&amp;display_name=tag&amp;label=release&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=github&amp;logoColor=white" alt="Release"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/downloads/AreChen/openplayer-plugins/total?label=downloads&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Downloads"></a>
  <a href="#stars"><img src="https://img.shields.io/github/stars/AreChen/openplayer-plugins?label=stars&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Stars"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/AreChen/openplayer-plugins/release.yml?branch=main&amp;label=CI&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=githubactions&amp;logoColor=white" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-7753B7?style=flat-square&amp;labelColor=302B3D" alt="MIT"></a>
</p>

<p align="center">
  <a href="#install"><img src="https://img.shields.io/badge/%E5%AE%89%E8%A3%85%E6%8F%92%E4%BB%B6-7652C5?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="安装插件"></a>
  <a href="https://github.com/AreChen/OpenPlayer"><img src="https://img.shields.io/badge/OpenPlayer-292436?style=for-the-badge&amp;logo=homepage&amp;logoColor=white" alt="OpenPlayer"></a>
  <a href="https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md"><img src="https://img.shields.io/badge/SDK-292436?style=for-the-badge&amp;logo=readthedocs&amp;logoColor=white" alt="SDK"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/issues"><img src="https://img.shields.io/badge/%E5%8F%8D%E9%A6%88%E9%97%AE%E9%A2%98-292436?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="反馈问题"></a>
</p>

<p align="center">
  <a href="README.md"><img src="https://img.shields.io/badge/English-494458?style=flat" alt="English" height="24"></a>
  <img src="https://img.shields.io/badge/%E2%9C%93_%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-7753C5?style=flat" alt="✓ 简体中文" height="24">
  <a href="docs/readme/zh-Hant.md"><img src="https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-494458?style=flat" alt="繁體中文" height="24"></a>
  <a href="docs/readme/ja-JP.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-494458?style=flat" alt="日本語" height="24"></a>
  <a href="docs/readme/ko-KR.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-494458?style=flat" alt="한국어" height="24"></a>
  <a href="docs/readme/es-ES.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-494458?style=flat" alt="Español" height="24"></a>
  <a href="docs/readme/pt-BR.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs_%28Brasil%29-494458?style=flat" alt="Português (Brasil)" height="24"></a>
  <a href="docs/readme/fr-FR.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-494458?style=flat" alt="Français" height="24"></a>
  <a href="docs/readme/de-DE.md"><img src="https://img.shields.io/badge/Deutsch-494458?style=flat" alt="Deutsch" height="24"></a>
</p>

<a name="install"></a>

## 安装插件

打开 **设置 → 插件 → 发现**，选择插件并确认所需权限。新安装的插件默认启用，插件中心会根据系统和处理器架构筛选可用插件。

也可以把可信的 `.opplugin` 文件拖入播放窗口或设置窗口，预览后确认安装。插件与播放器独立分发。

[OpenPlayer](https://github.com/AreChen/OpenPlayer/releases/latest) · [.opplugin](https://github.com/AreChen/openplayer-plugins/releases/latest) · [打包指南](native/README.md)

## 插件清单

以下 11 个插件需要 **OpenPlayer 3.6.0 或更高版本**。「全平台」包括 Windows x64、macOS Intel 与 Apple 芯片、Linux x64 与 ARM64。Linux ARM64 指插件支持，播放器的 Linux 官方安装包只提供 x64。点击插件名查看对应的 Skill。

| 插件 | 使用场景 | 系统与依赖 | AI 工具示例 |
| --- | --- | --- | --- |
| [媒体库](native/media-library/skills/media-library/SKILL.md) | 索引已授权的目录和已连接的媒体库，浏览影片与分集，纠正 TMDB 匹配并继续观看。 | 全平台 | `search` |
| [网络流](native/catalog/v3/network-stream/SKILL.md) | 打开网络地址并播放媒体。 | 全平台 | `open` |
| [IPTV 频道](native/catalog/v3/iptv/SKILL.md) | 加载 M3U 频道列表，搜索分组、选择频道和切换播放源。 | 全平台<br>M3U | `search` |
| [多路播放墙](native/catalog/v3/multi-stream-wall/SKILL.md) | 同时观看最多 16 路本地视频和直播，切换声音或同步控制本地视频。 | 全平台 | `focus` |
| [AI 实时字幕](native/catalog/v3/ai-subtitles/SKILL.md) | 在本机识别语音，使用 Responses 接口翻译字幕，支持导出双语 SRT。 | 全平台<br>语音模型 | `recognize` |
| [字幕排版](native/catalog/v3/subtitle-typography/SKILL.md) | 在轨道与字幕面板调整字体、颜色、位置和样式。 | 全平台 | `scale` |
| [截图录制](native/catalog/v3/capture-tools/SKILL.md) | 保存视频截图，录制当前媒体并选择封装与视频编码。 | 全平台 | `screenshot` |
| [视频导出](native/catalog/v3/segment-export/SKILL.md) | 选取整片或片段，导出为 MP4、MKV、GIF 或动态 WebP。 | 全平台<br>FFmpeg | `export` |
| [LSFG4 插帧](native/gpu/lsfg4/skills/lsfg4/SKILL.md) | 使用 LSFG4-VK 和已安装的 Lossless Scaling 27515791 为 SDR 视频插帧。 | Windows x64<br>Vulkan + Lossless Scaling | `set` |
| [XeFG 插帧](native/catalog/v3/xefg/SKILL.md) | 在 Windows x64 上调节 CUDA XeMFG 插帧和倍数。 | Windows x64<br>CUDA + XeMFG | `set` |
| [DLSS NR](native/catalog/v3/dlssnr/SKILL.md) | 调节 DLSS 神经渲染，并对比增强画面与原始帧。 | Windows x64<br>NVIDIA RTX + NGX | `set` |

本地语音识别在 Windows 上支持 CPU 和 CUDA，在 macOS 上支持 CPU 和 Metal，在 Linux 上使用 CPU。语音模型需单独下载。画质增强插件需要兼容硬件和表中列出的运行库。

## AI 助手

AI 接入默认关闭。在 **设置 → AI 接入** 中开启后，可选择 Codex、Claude Code、OpenCode 或 Pi。Pi 需要兼容的 MCP 适配器。

> 读一下这集的字幕，给我一份带时间戳的摘要。

> 把这个视频的字幕放大到 125%。

每个插件都提供 Skill 和可调用的工具。通过 `plugin_list` 查看已启用插件的能力，再用 `plugin_call` 调用。

接入的助手可以访问本地媒体和历史记录，客户端可能将内容发送给云端模型。 [MCP & Agent Skills](https://github.com/AreChen/OpenPlayer/blob/main/docs/architecture/control-3.zh-CN.md)

## 开发与贡献

从 `native/` 下的插件清单入手，声明支持的平台、权限和 AI 能力，并在独立的播放器配置中测试打包结果。

[Rust SDK 3](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md) · [Plugin CLI](https://github.com/AreChen/OpenPlayer/tree/main/tools/plugin-cli) · [构建指南](native/README.md) · [GPU](native/gpu/README.md) · [Issues](https://github.com/AreChen/openplayer-plugins/issues)

## 贡献者

<a href="https://github.com/AreChen/openplayer-plugins/graphs/contributors"><img src="https://contrib.rocks/image?repo=AreChen/openplayer-plugins" alt="贡献者"></a>

[全部贡献者](https://github.com/AreChen/openplayer-plugins/graphs/contributors) · [参与翻译](native/catalog/locales) · [contrib.rocks](https://contrib.rocks/)

<a name="stars"></a>

## 星标增长曲线

<a href="https://www.star-history.com/?repos=AreChen%2Fopenplayer-plugins&amp;type=date&amp;legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left&amp;theme=dark">
    <img src="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left" width="720" alt="星标增长曲线 · AreChen/openplayer-plugins">
  </picture>
</a>

## 许可证

[MIT](LICENSE)
