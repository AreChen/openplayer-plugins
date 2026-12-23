# OpenPlayer 官方插件

[English](README.md) · [中文](README.zh-CN.md)

这里是 [OpenPlayer](https://github.com/AreChen/OpenPlayer) 的官方插件源码、示例、构建工具和 `.opplugin` 发布包仓库。

原生版 OpenPlayer 的插件由 Rust 工作区独立构建。[SDK 3 构建指南](native/README.md)介绍十个插件的本地安装包、工具声明、Skill 和单独保留的 SDK 2 兼容目录。

使用 OpenPlayer 3.4.0 或更高版本，可在插件中心更新[视频导出](native/catalog/v3/segment-export/SKILL.md)和[截图录像](native/catalog/v3/capture-tools/SKILL.md)。安装 FFmpeg 后，可将整片或选区导出为 MP4、MKV、GIF 或动态 WebP。Windows 用户还可选择截取原画，或保留支持的 NR 和 LSFG4 增强效果。

[媒体库 3.1.1](native/media-library/README.md)需要 OpenPlayer 3.1.0。它通过原生页面管理本地目录、Jellyfin、OpenList 和 WebDAV。可选的 TMDB 匹配、批量标注与中断续做见[媒体库助手指南](native/media-library/skills/media-library/SKILL.md)。

使用 OpenPlayer 3.1时，从**设置 → 插件中心 → 发现**安装插件或确认导入本地 `.opplugin` 包前，请先检查权限。新安装的插件默认启用，可在**设置 → 插件中心**停用。AI 接入仍默认关闭。

## OpenPlayer 1.x 归档

下列历史插件面向 OpenPlayer SDK `1.6.0`。旧 SDK 类型覆盖宿主 API 兼容性检查、能力发现、运行时事件订阅、插件设置快照、支持前缀扫描和容量元数据的隔离存储、受校验网络请求、原生对话框、宿主受控的音视频片段导出、支持设置调节侧边栏透明度并带主题化 `.op-*` UI Kit 的自定义视图、AB 循环控制，以及受权限控制的 mpv 播放、滤镜、OSD 和脚本消息 API。

Action icon 支持 `tv`，适合 IPTV 这类电视式频道浏览插件；`stream` 仍用于通用网络流入口。

## 仓库结构

```text
plugins/
  capture-tools/
    manifest.json
    README.md
  iptv-channel-switcher/
    manifest.json
    README.md
    runtime/
      plugin.js
    view/
      index.html
      iptv.js
  multi-stream-wall/
    manifest.json
    README.md
    runtime/
      plugin.js
    view/
      index.html
  network-stream/
    manifest.json
    README.md
    runtime/
      plugin.js
  segment-export/
    manifest.json
    README.md
    runtime/
      plugin.js
    view/
      index.html
  subtitle-typography/
    manifest.json
    README.md
packages/
  sdk/
    index.d.ts
    index.js
templates/
  runtime-plugin/
scripts/
  validate-manifest.mjs
  package-plugin.mjs
dist/
```

`plugins/` 下的每个目录都是一个独立插件包。插件必须包含根目录 `manifest.json`。可选的运行时代码和资源文件应放在同一个插件目录中。

`packages/sdk` 提供注入式 `openplayer` 运行时 API 的 TypeScript 类型；`templates/runtime-plugin` 是 worker 插件的最小模板。

插件 manifest 会包含 SDK 兼容性和维护信息：`apiVersion`、`minHostVersion`、`author` 和 `updateUrl`。

插件作者参考：

- [宿主插件总览](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/README.md)
  是 manifest 行为、自定义视图、标准 `.op-*` UI 类、权限和校验规则的权威文档。
- [SDK 1.6 开发者指南](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/sdk-1.6-developer-guide.md)
  是运行时桥接、通用可组合媒体工作流和存储生命周期规则的权威文档，包括
  `contributes.storage`、安装默认值、升级迁移和卸载清理。

## 官方插件

- `Capture Tools`：截图和轻量录制工具，支持选择截图格式、录制封装和保存目录。
- `Subtitle Typography`：字幕字体、字号、缩放、位置、颜色、描边和阴影控制。
- `Network Stream`：RTSP、RTMP、HTTP(S) 和 HLS 网络流播放入口，通过插件自有运行时命令复用 OpenPlayer 原生网络流对话框和历史记录。
- `IPTV Channel Switcher`：面向 best-fan IPTV M3U8 播放列表的电视式频道浏览器，支持频道图标、同名频道聚合、播放列表刷新、单频道多源切换和侧边面板透明度设置。
- `Multi-Stream Wall`：支持 RTSP、RTMP、HTTP(S)、HLS 和 WebRTC/WHEP 的多路分屏监控墙，可选显示延迟和码率信息，支持原生圆角视口、浏览器 WebRTC 视口和弹窗时临时隐藏视频层。
- `Segment Export`：侧边面板式片段导出工具，可把指定音频片段导出为 `wav`、`mp3`、`m4a` 或 `flac`，也可把指定视频片段导出为 `mp4` 或 `mkv`，由 OpenPlayer 宿主受控写入导出目录。

## 构建

```powershell
npm run build
```

构建脚本会校验所有插件 manifest，并把 `.opplugin` 包写入 `dist/`。

需要持久化状态的运行时插件可通过 `contributes.storage` 声明插件私有
schema 版本和小型 JSON 默认值。OpenPlayer 会在安装/升级时初始化缺失的
默认值，通过 `openplayer.storage.info()` 向插件暴露迁移判断所需元数据，并
在插件迁移完成后接受 `openplayer.storage.markMigrated()` 标记，卸载插件时
清理对应存储。缓存较多的插件可以使用
`openplayer.storage.list({ prefix, limit })`，并结合 `storage.info()` 返回的
`totalBytes` 和 `maxValueBytes` 清理私有缓存块，而不需要直接访问 redb。

## 安装

从 Releases 页面下载 `.opplugin` 文件后，可以在 OpenPlayer 的插件设置页安装，也可以直接拖拽到播放器窗口中安装。

## 许可证

MIT。详见 [LICENSE](LICENSE)。
