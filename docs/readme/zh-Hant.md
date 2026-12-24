<p align="center">
  <a href="https://github.com/AreChen/OpenPlayer"><img src="../../docs/assets/readme/openplayer-orbit.webp" alt="OpenPlayer" width="100%"></a>
</p>

<h1 align="center">OpenPlayer Plugins</h1>

<p align="center">
  <strong>OpenPlayer 官方外掛。依需要加入媒體庫、即時字幕及 GPU 畫質增強功能。</strong>
</p>

<p align="center">
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/v/release/AreChen/openplayer-plugins?sort=semver&amp;display_name=tag&amp;label=release&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=github&amp;logoColor=white" alt="Release"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/downloads/AreChen/openplayer-plugins/total?label=downloads&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Downloads"></a>
  <a href="#stars"><img src="https://img.shields.io/github/stars/AreChen/openplayer-plugins?label=stars&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Stars"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/AreChen/openplayer-plugins/release.yml?branch=main&amp;label=CI&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=githubactions&amp;logoColor=white" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-7753B7?style=flat-square&amp;labelColor=302B3D" alt="MIT"></a>
</p>

<p align="center">
  <a href="#install"><img src="https://img.shields.io/badge/%E5%AE%89%E8%A3%9D%E5%A4%96%E6%8E%9B-7652C5?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="安裝外掛"></a>
  <a href="https://github.com/AreChen/OpenPlayer"><img src="https://img.shields.io/badge/OpenPlayer-292436?style=for-the-badge&amp;logo=homepage&amp;logoColor=white" alt="OpenPlayer"></a>
  <a href="https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md"><img src="https://img.shields.io/badge/SDK-292436?style=for-the-badge&amp;logo=readthedocs&amp;logoColor=white" alt="SDK"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/issues"><img src="https://img.shields.io/badge/%E5%9B%9E%E5%A0%B1%E5%95%8F%E9%A1%8C-292436?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="回報問題"></a>
</p>

<p align="center">
  <a href="../../README.md"><img src="https://img.shields.io/badge/English-494458?style=flat" alt="English" height="24"></a>
  <a href="../../README.zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-494458?style=flat" alt="简体中文" height="24"></a>
  <img src="https://img.shields.io/badge/%E2%9C%93_%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-7753C5?style=flat" alt="✓ 繁體中文" height="24">
  <a href="../../docs/readme/ja-JP.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-494458?style=flat" alt="日本語" height="24"></a>
  <a href="../../docs/readme/ko-KR.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-494458?style=flat" alt="한국어" height="24"></a>
  <a href="../../docs/readme/es-ES.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-494458?style=flat" alt="Español" height="24"></a>
  <a href="../../docs/readme/pt-BR.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs_%28Brasil%29-494458?style=flat" alt="Português (Brasil)" height="24"></a>
  <a href="../../docs/readme/fr-FR.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-494458?style=flat" alt="Français" height="24"></a>
  <a href="../../docs/readme/de-DE.md"><img src="https://img.shields.io/badge/Deutsch-494458?style=flat" alt="Deutsch" height="24"></a>
</p>

<a name="install"></a>

## 安裝外掛

開啟 **設定 → 外掛 → 發現**，選擇外掛並確認所需權限。新安裝的外掛預設啟用，清單會依照作業系統與處理器架構篩選。

也可以將可信任的 `.opplugin` 檔案拖曳到播放或設定視窗，預覽後確認安裝。外掛與播放器分開發佈。

[OpenPlayer](https://github.com/AreChen/OpenPlayer/releases/latest) · [.opplugin](https://github.com/AreChen/openplayer-plugins/releases/latest) · [封裝指南](../../native/README.md)

## 外掛清單

以下 11 個外掛需要 **OpenPlayer 3.6.0 或更新版本**。「全平台」包含 Windows x64、macOS Intel 與 Apple 晶片、Linux x64 與 ARM64。Linux ARM64 指外掛支援，播放器的 Linux 官方安裝套件僅提供 x64。點選外掛名稱查看對應的 Skill。

| 外掛 | 使用情境 | 系統與相依項目 | AI 工具範例 |
| --- | --- | --- | --- |
| [媒體庫](../../native/media-library/skills/media-library/SKILL.md) | 為已授權的資料夾和已連線的媒體庫建立索引，尋找電影與劇集、修正 TMDB 配對結果並接續播放。 | 全平台 | `search` |
| [網路串流](../../native/catalog/v3/network-stream/SKILL.md) | 開啟網址並播放媒體。 | 全平台 | `open` |
| [IPTV 頻道](../../native/catalog/v3/iptv/SKILL.md) | 載入 M3U 清單、瀏覽群組並切換直播串流。 | 全平台<br>M3U | `search` |
| [多路播放牆](../../native/catalog/v3/multi-stream-wall/SKILL.md) | 同時觀看最多 16 路本機影片與直播。可選擇音訊來源或同步播放本機影片。 | 全平台 | `focus` |
| [AI 即時字幕](../../native/catalog/v3/ai-subtitles/SKILL.md) | 在本機將語音轉為文字，透過 Responses 翻譯字幕，並匯出雙語 SRT 檔案。 | 全平台<br>語音模型 | `recognize` |
| [字幕排版](../../native/catalog/v3/subtitle-typography/SKILL.md) | 在「軌道與字幕」面板調整字型、色彩、位置與樣式。 | 全平台 | `scale` |
| [截圖與錄影](../../native/catalog/v3/capture-tools/SKILL.md) | 儲存影片畫面，或選擇容器格式與視訊編碼器來錄製目前的媒體。 | 全平台 | `screenshot` |
| [影片匯出](../../native/catalog/v3/segment-export/SKILL.md) | 將整部影片或選取的片段匯出為 MP4、MKV、GIF 或動態 WebP。 | 全平台<br>FFmpeg | `export` |
| [LSFG4 補幀](../../native/gpu/lsfg4/skills/lsfg4/SKILL.md) | 使用 LSFG4-VK 與已安裝的 Lossless Scaling 組建 27515791 為 SDR 影片補幀。 | Windows x64<br>Vulkan + Lossless Scaling | `set` |
| [XeFG 補幀](../../native/catalog/v3/xefg/SKILL.md) | 在 Windows x64 上調整 CUDA XeMFG 補幀功能與倍率。 | Windows x64<br>CUDA + XeMFG | `set` |
| [DLSS NR](../../native/catalog/v3/dlssnr/SKILL.md) | 調整 DLSS 神經渲染，比較增強畫面與原始畫面。 | Windows x64<br>NVIDIA RTX + NGX | `set` |

本機語音辨識在 Windows 上支援 CPU 和 CUDA，在 macOS 上支援 CPU 和 Metal，在 Linux 上使用 CPU。語音模型須另行下載。畫質增強外掛需要相容硬體及表列的執行階段。

## AI 助理

AI 存取功能預設關閉。在 **設定 → AI 接入** 啟用後，可選擇 Codex、Claude Code、OpenCode 或 Pi。Pi 需要相容的 MCP 轉接器。

> 閱讀這一集的字幕，提供一份附時間戳記的摘要。

> 把這部影片的字幕放大到 125%。

每個外掛都提供 Skill 及可呼叫的工具。用 `plugin_list` 查看已啟用的外掛，再用 `plugin_call` 呼叫工具。

已連接的助理可存取本機媒體與歷史紀錄，用戶端可能將內容傳送至雲端模型。 [MCP & Agent Skills](https://github.com/AreChen/OpenPlayer/blob/main/docs/architecture/control-3.zh-CN.md)

## 開發與貢獻

參考 `native/` 內的外掛資訊清單，宣告支援的平台、權限和 AI 功能，並在獨立的播放器設定檔中測試套件。

[Rust SDK 3](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md) · [Plugin CLI](https://github.com/AreChen/OpenPlayer/tree/main/tools/plugin-cli) · [建置指南](../../native/README.md) · [GPU](../../native/gpu/README.md) · [Issues](https://github.com/AreChen/openplayer-plugins/issues)

## 貢獻者

<a href="https://github.com/AreChen/openplayer-plugins/graphs/contributors"><img src="https://contrib.rocks/image?repo=AreChen/openplayer-plugins" alt="貢獻者"></a>

[所有貢獻者](https://github.com/AreChen/openplayer-plugins/graphs/contributors) · [協助翻譯](../../native/catalog/locales) · [contrib.rocks](https://contrib.rocks/)

<a name="stars"></a>

## 星號成長曲線

<a href="https://www.star-history.com/?repos=AreChen%2Fopenplayer-plugins&amp;type=date&amp;legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left&amp;theme=dark">
    <img src="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left" width="720" alt="星號成長曲線 · AreChen/openplayer-plugins">
  </picture>
</a>

## 授權條款

[MIT](../../LICENSE)
