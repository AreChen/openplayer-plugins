# OpenPlayer 官方插件

[English](README.md) · [中文](README.zh-CN.md)

这里是 [OpenPlayer](https://github.com/AreChen/OpenPlayer) 的官方插件源码、示例、构建工具和 `.opplugin` 发布包仓库。

播放器主仓库负责插件宿主 API、运行时行为和安全模型；本仓库负责官方插件实现代码和可安装的插件发布资产。

## 仓库结构

```text
plugins/
  capture-tools/
    manifest.json
    README.md
  network-stream/
    manifest.json
    README.md
  subtitle-typography/
    manifest.json
    README.md
scripts/
  validate-manifest.mjs
  package-plugin.mjs
dist/
```

`plugins/` 下的每个目录都是一个独立插件包。插件必须包含根目录 `manifest.json`。可选的运行时代码和资源文件应放在同一个插件目录中。

## 官方插件

- `Capture Tools`：截图和轻量录制工具，支持选择截图格式、录制封装和保存目录。
- `Subtitle Typography`：字幕字体、字号、缩放、位置、颜色、描边和阴影控制。
- `Network Stream`：RTSP、RTMP 和 HTTP(S) 网络流播放入口，复用 OpenPlayer 原生网络流对话框和历史记录。

## 构建

```powershell
npm run build
```

构建脚本会校验所有插件 manifest，并把 `.opplugin` 包写入 `dist/`。

## 安装

从 Releases 页面下载 `.opplugin` 文件后，可以在 OpenPlayer 的插件设置页安装，也可以直接拖拽到播放器窗口中安装。

## 许可证

MIT。详见 [LICENSE](LICENSE)。
