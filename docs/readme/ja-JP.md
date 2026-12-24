<p align="center">
  <a href="https://github.com/AreChen/OpenPlayer"><img src="../../docs/assets/readme/openplayer-orbit.webp" alt="OpenPlayer" width="100%"></a>
</p>

<h1 align="center">OpenPlayer Plugins</h1>

<p align="center">
  <strong>OpenPlayer 公式プラグイン。メディアライブラリやリアルタイム字幕、GPU による高画質化を追加できます。</strong>
</p>

<p align="center">
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/v/release/AreChen/openplayer-plugins?sort=semver&amp;display_name=tag&amp;label=release&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=github&amp;logoColor=white" alt="Release"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/downloads/AreChen/openplayer-plugins/total?label=downloads&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Downloads"></a>
  <a href="#stars"><img src="https://img.shields.io/github/stars/AreChen/openplayer-plugins?label=stars&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Stars"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/AreChen/openplayer-plugins/release.yml?branch=main&amp;label=CI&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=githubactions&amp;logoColor=white" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-7753B7?style=flat-square&amp;labelColor=302B3D" alt="MIT"></a>
</p>

<p align="center">
  <a href="#install"><img src="https://img.shields.io/badge/%E3%82%A4%E3%83%B3%E3%82%B9%E3%83%88%E3%83%BC%E3%83%AB-7652C5?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="インストール"></a>
  <a href="https://github.com/AreChen/OpenPlayer"><img src="https://img.shields.io/badge/OpenPlayer-292436?style=for-the-badge&amp;logo=homepage&amp;logoColor=white" alt="OpenPlayer"></a>
  <a href="https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md"><img src="https://img.shields.io/badge/SDK-292436?style=for-the-badge&amp;logo=readthedocs&amp;logoColor=white" alt="SDK"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/issues"><img src="https://img.shields.io/badge/%E5%95%8F%E9%A1%8C%E3%81%AE%E5%A0%B1%E5%91%8A-292436?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="問題の報告"></a>
</p>

<p align="center">
  <a href="../../README.md"><img src="https://img.shields.io/badge/English-494458?style=flat" alt="English" height="24"></a>
  <a href="../../README.zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-494458?style=flat" alt="简体中文" height="24"></a>
  <a href="../../docs/readme/zh-Hant.md"><img src="https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-494458?style=flat" alt="繁體中文" height="24"></a>
  <img src="https://img.shields.io/badge/%E2%9C%93_%E6%97%A5%E6%9C%AC%E8%AA%9E-7753C5?style=flat" alt="✓ 日本語" height="24">
  <a href="../../docs/readme/ko-KR.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-494458?style=flat" alt="한국어" height="24"></a>
  <a href="../../docs/readme/es-ES.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-494458?style=flat" alt="Español" height="24"></a>
  <a href="../../docs/readme/pt-BR.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs_%28Brasil%29-494458?style=flat" alt="Português (Brasil)" height="24"></a>
  <a href="../../docs/readme/fr-FR.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-494458?style=flat" alt="Français" height="24"></a>
  <a href="../../docs/readme/de-DE.md"><img src="https://img.shields.io/badge/Deutsch-494458?style=flat" alt="Deutsch" height="24"></a>
</p>

<a name="install"></a>

## インストール

**設定 → プラグイン → 見つける** でプラグインを選び、必要な権限を確認します。OS と CPU アーキテクチャに対応するものが表示され、新規インストール時に有効になります。

信頼できる `.opplugin` ファイルを再生画面または設定画面にドロップし、プレビューを確認してインストールすることもできます。プラグインは本体と別に配布しています。

[OpenPlayer](https://github.com/AreChen/OpenPlayer/releases/latest) · [.opplugin](https://github.com/AreChen/openplayer-plugins/releases/latest) · [パッケージ作成ガイド](../../native/README.md)

## プラグイン一覧

以下の 11 個のプラグインには **OpenPlayer 3.6.0 以降** が必要です。「共通」は Windows x64、macOS（Intel と Apple シリコン）、Linux（x64 と ARM64）に対応します。Linux ARM64 はプラグインの対応環境で、公式の Linux 版プレーヤーは x64 向けです。名前を選ぶと Skill を確認できます。

| プラグイン | できること | 環境と要件 | AI ツールの例 |
| --- | --- | --- | --- |
| [メディアライブラリ](../../native/media-library/skills/media-library/SKILL.md) | 許可したフォルダーと接続済みのライブラリに索引を作成し、映画やエピソードの検索、TMDB の照合結果の修正、続きからの再生ができます。 | 共通 | `search` |
| [ネットワークストリーム](../../native/catalog/v3/network-stream/SKILL.md) | ネットワーク上の URL からメディアを開いて再生します。 | 共通 | `open` |
| [IPTV チャンネル](../../native/catalog/v3/iptv/SKILL.md) | M3U リストを読み込み、グループを閲覧してライブ配信を切り替えます。 | 共通<br>M3U | `search` |
| [マルチストリーム表示](../../native/catalog/v3/multi-stream-wall/SKILL.md) | ローカル動画やライブ配信を最大 16 本まで同時に表示。音声の選択やローカル動画の同期再生ができます。 | 共通 | `focus` |
| [AI 字幕](../../native/catalog/v3/ai-subtitles/SKILL.md) | 端末上で音声を文字に起こし、Responses で字幕を翻訳して、2 言語の SRT ファイルを書き出します。 | 共通<br>音声モデル | `recognize` |
| [字幕の書式](../../native/catalog/v3/subtitle-typography/SKILL.md) | 「トラックと字幕」パネルでフォント、色、位置、スタイルを調整できます。 | 共通 | `scale` |
| [スクリーンショットと録画](../../native/catalog/v3/capture-tools/SKILL.md) | 動画のフレームを保存したり、コンテナ形式と映像コーデックを選んで再生中のメディアを録画したりできます。 | 共通 | `screenshot` |
| [動画の書き出し](../../native/catalog/v3/segment-export/SKILL.md) | 動画全体または選択範囲を MP4、MKV、GIF、アニメーション WebP で書き出します。 | 共通<br>FFmpeg | `export` |
| [LSFG4 フレーム生成](../../native/gpu/lsfg4/skills/lsfg4/SKILL.md) | LSFG4-VK とインストール済みの Lossless Scaling ビルド 27515791 で SDR 動画のフレームを補間します。 | Windows x64<br>Vulkan + Lossless Scaling | `set` |
| [XeFG フレーム生成](../../native/catalog/v3/xefg/SKILL.md) | Windows x64 で CUDA XeMFG のフレーム生成と倍率を調整できます。 | Windows x64<br>CUDA + XeMFG | `set` |
| [DLSS NR](../../native/catalog/v3/dlssnr/SKILL.md) | DLSS ニューラルレンダリングを調整し、処理後の映像を元のフレームと比較できます。 | Windows x64<br>NVIDIA RTX + NGX | `set` |

ローカル音声認識は Windows で CPU と CUDA、macOS で CPU と Metal、Linux で CPU を使います。音声モデルは別途ダウンロードします。高画質化には対応 GPU と表記のランタイムが必要です。

## AI アシスタント

AI アクセスは初期設定でオフです。**設定 → AI アクセス** で有効にし、Codex、Claude Code、OpenCode、Pi のいずれかを選びます。Pi には対応する MCP アダプターが必要です。

> このエピソードの字幕を読んで、タイムスタンプ付きの要約を作って。

> この動画の字幕を 125% に拡大して。

各プラグインには Skill とツールが付属します。`plugin_list` で有効なプラグインを調べ、`plugin_call` でツールを呼び出します。

接続したアシスタントはローカルメディアや履歴にアクセスできます。クライアントがコンテンツをクラウドモデルに送信する場合があります。 [MCP & Agent Skills](https://github.com/AreChen/OpenPlayer/blob/main/docs/architecture/control-3.md)

## 開発に参加する

`native/` のマニフェストを参考に、対応環境、権限、AI 機能を宣言します。パッケージのテストには独立したプレーヤープロファイルを使ってください。

[Rust SDK 3](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md) · [Plugin CLI](https://github.com/AreChen/OpenPlayer/tree/main/tools/plugin-cli) · [ビルド手順](../../native/README.md) · [GPU](../../native/gpu/README.md) · [Issues](https://github.com/AreChen/openplayer-plugins/issues)

## 貢献者

<a href="https://github.com/AreChen/openplayer-plugins/graphs/contributors"><img src="https://contrib.rocks/image?repo=AreChen/openplayer-plugins" alt="貢献者"></a>

[貢献者一覧](https://github.com/AreChen/openplayer-plugins/graphs/contributors) · [翻訳に参加](../../native/catalog/locales) · [contrib.rocks](https://contrib.rocks/)

<a name="stars"></a>

## スター数の推移

<a href="https://www.star-history.com/?repos=AreChen%2Fopenplayer-plugins&amp;type=date&amp;legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left&amp;theme=dark">
    <img src="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left" width="720" alt="スター数の推移 · AreChen/openplayer-plugins">
  </picture>
</a>

## ライセンス

[MIT](../../LICENSE)
