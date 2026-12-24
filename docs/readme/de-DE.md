<p align="center">
  <a href="https://github.com/AreChen/OpenPlayer"><img src="../../docs/assets/readme/openplayer-orbit.webp" alt="OpenPlayer" width="100%"></a>
</p>

<h1 align="center">OpenPlayer Plugins</h1>

<p align="center">
  <strong>Offizielle OpenPlayer-Plugins für die Mediathek, Live-Untertitel und GPU-gestützte Bildverbesserung.</strong>
</p>

<p align="center">
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/v/release/AreChen/openplayer-plugins?sort=semver&amp;display_name=tag&amp;label=release&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=github&amp;logoColor=white" alt="Release"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/downloads/AreChen/openplayer-plugins/total?label=downloads&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Downloads"></a>
  <a href="#stars"><img src="https://img.shields.io/github/stars/AreChen/openplayer-plugins?label=stars&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Stars"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/AreChen/openplayer-plugins/release.yml?branch=main&amp;label=CI&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=githubactions&amp;logoColor=white" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-7753B7?style=flat-square&amp;labelColor=302B3D" alt="MIT"></a>
</p>

<p align="center">
  <a href="#install"><img src="https://img.shields.io/badge/Plugins_installieren-7652C5?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="Plugins installieren"></a>
  <a href="https://github.com/AreChen/OpenPlayer"><img src="https://img.shields.io/badge/OpenPlayer-292436?style=for-the-badge&amp;logo=homepage&amp;logoColor=white" alt="OpenPlayer"></a>
  <a href="https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md"><img src="https://img.shields.io/badge/SDK-292436?style=for-the-badge&amp;logo=readthedocs&amp;logoColor=white" alt="SDK"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/issues"><img src="https://img.shields.io/badge/Fehler_melden-292436?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="Fehler melden"></a>
</p>

<p align="center">
  <a href="../../README.md"><img src="https://img.shields.io/badge/English-494458?style=flat" alt="English" height="24"></a>
  <a href="../../README.zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-494458?style=flat" alt="简体中文" height="24"></a>
  <a href="../../docs/readme/zh-Hant.md"><img src="https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-494458?style=flat" alt="繁體中文" height="24"></a>
  <a href="../../docs/readme/ja-JP.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-494458?style=flat" alt="日本語" height="24"></a>
  <a href="../../docs/readme/ko-KR.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-494458?style=flat" alt="한국어" height="24"></a>
  <a href="../../docs/readme/es-ES.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-494458?style=flat" alt="Español" height="24"></a>
  <a href="../../docs/readme/pt-BR.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs_%28Brasil%29-494458?style=flat" alt="Português (Brasil)" height="24"></a>
  <a href="../../docs/readme/fr-FR.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-494458?style=flat" alt="Français" height="24"></a>
  <img src="https://img.shields.io/badge/%E2%9C%93_Deutsch-7753C5?style=flat" alt="✓ Deutsch" height="24">
</p>

<a name="install"></a>

## Plugins installieren

Öffne **Einstellungen → Plugins → Entdecken**, wähle ein Plugin und prüfe die Berechtigungen. Der Katalog filtert nach Betriebssystem und Architektur. Neue Plugins sind nach der Installation aktiviert.

Du kannst auch eine vertrauenswürdige `.opplugin`-Datei in das Player- oder Einstellungsfenster ziehen und die Installation nach der Vorschau bestätigen. Plugins werden separat bereitgestellt.

[OpenPlayer](https://github.com/AreChen/OpenPlayer/releases/latest) · [.opplugin](https://github.com/AreChen/openplayer-plugins/releases/latest) · [Pakete erstellen](../../native/README.md)

## Plugin-Katalog

Diese 11 Plugins benötigen **OpenPlayer ab Version 3.6.0**. „Alle“ umfasst Windows x64, macOS auf Intel und Apple Silicon sowie Linux x64 und ARM64. Für Linux unterstützen die Plugins auch ARM64. Die offiziellen Linux-Pakete des Players gibt es für x64. Wähle den Namen eines Plugins, um seinen Skill zu öffnen.

| Plugin | Anwendung | System und Voraussetzungen | KI-Werkzeug |
| --- | --- | --- | --- |
| [Mediathek](../../native/media-library/skills/media-library/SKILL.md) | Freigegebene Ordner und verbundene Mediatheken indizieren, Filme und Folgen finden, TMDB-Zuordnungen korrigieren und die Wiedergabe fortsetzen. | Alle | `search` |
| [Netzwerkstream](../../native/catalog/v3/network-stream/SKILL.md) | Medien über eine Netzwerk-URL öffnen und abspielen. | Alle | `open` |
| [IPTV-Sender](../../native/catalog/v3/iptv/SKILL.md) | M3U-Liste laden, Gruppen durchsuchen und zwischen Livestreams wechseln. | Alle<br>M3U | `search` |
| [Stream-Kachelansicht](../../native/catalog/v3/multi-stream-wall/SKILL.md) | Bis zu 16 lokale Videos und Livestreams gleichzeitig ansehen. Eine Tonquelle auswählen oder die lokale Wiedergabe synchronisieren. | Alle | `focus` |
| [KI-Untertitel](../../native/catalog/v3/ai-subtitles/SKILL.md) | Audio auf dem Gerät transkribieren, Untertitel mit Responses übersetzen und zweisprachige SRT-Dateien exportieren. | Alle<br>Sprachmodell | `recognize` |
| [Untertitelformatierung](../../native/catalog/v3/subtitle-typography/SKILL.md) | Schriftart, Farben, Position und Stil im Bereich „Spuren und Untertitel“ anpassen. | Alle | `scale` |
| [Screenshots und Aufnahme](../../native/catalog/v3/capture-tools/SKILL.md) | Einzelbilder speichern und die aktuellen Medien mit dem gewünschten Containerformat und Videocodec aufnehmen. | Alle | `screenshot` |
| [Videoexport](../../native/catalog/v3/segment-export/SKILL.md) | Gesamtes Video oder einen Abschnitt als MP4, MKV, GIF oder animiertes WebP exportieren. | Alle<br>FFmpeg | `export` |
| [LSFG4-Framegenerierung](../../native/gpu/lsfg4/skills/lsfg4/SKILL.md) | Zwischenbilder für SDR-Videos mit LSFG4-VK und dem installierten Lossless Scaling (Build 27515791) berechnen. | Windows x64<br>Vulkan + Lossless Scaling | `set` |
| [XeFG-Framegenerierung](../../native/catalog/v3/xefg/SKILL.md) | CUDA XeMFG-Framegenerierung und Multiplikator unter Windows x64 anpassen. | Windows x64<br>CUDA + XeMFG | `set` |
| [DLSS NR](../../native/catalog/v3/dlssnr/SKILL.md) | Neuronales Rendering mit DLSS anpassen und das Ergebnis mit dem Originalbild vergleichen. | Windows x64<br>NVIDIA RTX + NGX | `set` |

Die lokale Spracherkennung nutzt unter Windows CPU oder CUDA, unter macOS CPU oder Metal und unter Linux die CPU. Lade das Modell separat herunter. Videoeffekte erfordern kompatible Hardware und die angegebenen Laufzeitbibliotheken.

## KI-Assistenten

Der KI-Zugriff ist standardmäßig deaktiviert. Aktiviere ihn unter **Einstellungen → KI-Zugriff** und wähle Codex, Claude Code, OpenCode oder Pi. Pi benötigt einen kompatiblen MCP-Adapter.

> Lies die Untertitel dieser Folge und fasse sie mit Zeitmarken zusammen.

> Vergrößere die Untertitel dieses Videos auf 125 %.

Jedes Plugin enthält einen Skill und Werkzeuge. Prüfe mit `plugin_list`, welche Plugins aktiv sind, und rufe ihre Werkzeuge mit `plugin_call` auf.

Verbundene Assistenten können auf lokale Medien und den Verlauf zugreifen. Der Client kann Inhalte an ein Cloud-Modell senden. [MCP & Agent Skills](https://github.com/AreChen/OpenPlayer/blob/main/docs/architecture/control-3.md)

## Entwicklung

Nutze ein Manifest aus `native/` als Vorlage. Gib Plattformen, Berechtigungen und KI-Funktionen an und teste das Paket mit einem eigenen Player-Profil.

[Rust SDK 3](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md) · [Plugin CLI](https://github.com/AreChen/OpenPlayer/tree/main/tools/plugin-cli) · [Build-Anleitung](../../native/README.md) · [GPU](../../native/gpu/README.md) · [Issues](https://github.com/AreChen/openplayer-plugins/issues)

## Mitwirkende

<a href="https://github.com/AreChen/openplayer-plugins/graphs/contributors"><img src="https://contrib.rocks/image?repo=AreChen/openplayer-plugins" alt="Mitwirkende"></a>

[Alle Mitwirkenden](https://github.com/AreChen/openplayer-plugins/graphs/contributors) · [Bei der Übersetzung helfen](../../native/catalog/locales) · [contrib.rocks](https://contrib.rocks/)

<a name="stars"></a>

## Sterne im Zeitverlauf

<a href="https://www.star-history.com/?repos=AreChen%2Fopenplayer-plugins&amp;type=date&amp;legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left&amp;theme=dark">
    <img src="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left" width="720" alt="Sterne im Zeitverlauf · AreChen/openplayer-plugins">
  </picture>
</a>

## Lizenz

[MIT](../../LICENSE)
