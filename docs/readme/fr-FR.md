<p align="center">
  <a href="https://github.com/AreChen/OpenPlayer"><img src="../../docs/assets/readme/openplayer-orbit.webp" alt="OpenPlayer" width="100%"></a>
</p>

<h1 align="center">OpenPlayer Plugins</h1>

<p align="center">
  <strong>Les extensions officielles d’OpenPlayer ajoutent une médiathèque, des sous-titres en direct et le traitement vidéo par GPU.</strong>
</p>

<p align="center">
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/v/release/AreChen/openplayer-plugins?sort=semver&amp;display_name=tag&amp;label=release&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=github&amp;logoColor=white" alt="Release"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/downloads/AreChen/openplayer-plugins/total?label=downloads&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Downloads"></a>
  <a href="#stars"><img src="https://img.shields.io/github/stars/AreChen/openplayer-plugins?label=stars&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Stars"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/AreChen/openplayer-plugins/release.yml?branch=main&amp;label=CI&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=githubactions&amp;logoColor=white" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-7753B7?style=flat-square&amp;labelColor=302B3D" alt="MIT"></a>
</p>

<p align="center">
  <a href="#install"><img src="https://img.shields.io/badge/Installer_des_extensions-7652C5?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="Installer des extensions"></a>
  <a href="https://github.com/AreChen/OpenPlayer"><img src="https://img.shields.io/badge/OpenPlayer-292436?style=for-the-badge&amp;logo=homepage&amp;logoColor=white" alt="OpenPlayer"></a>
  <a href="https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md"><img src="https://img.shields.io/badge/SDK-292436?style=for-the-badge&amp;logo=readthedocs&amp;logoColor=white" alt="SDK"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/issues"><img src="https://img.shields.io/badge/Signaler_un_bug-292436?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="Signaler un bug"></a>
</p>

<p align="center">
  <a href="../../README.md"><img src="https://img.shields.io/badge/English-494458?style=flat" alt="English" height="24"></a>
  <a href="../../README.zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-494458?style=flat" alt="简体中文" height="24"></a>
  <a href="../../docs/readme/zh-Hant.md"><img src="https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-494458?style=flat" alt="繁體中文" height="24"></a>
  <a href="../../docs/readme/ja-JP.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-494458?style=flat" alt="日本語" height="24"></a>
  <a href="../../docs/readme/ko-KR.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-494458?style=flat" alt="한국어" height="24"></a>
  <a href="../../docs/readme/es-ES.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-494458?style=flat" alt="Español" height="24"></a>
  <a href="../../docs/readme/pt-BR.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs_%28Brasil%29-494458?style=flat" alt="Português (Brasil)" height="24"></a>
  <img src="https://img.shields.io/badge/%E2%9C%93_Fran%C3%A7ais-7753C5?style=flat" alt="✓ Français" height="24">
  <a href="../../docs/readme/de-DE.md"><img src="https://img.shields.io/badge/Deutsch-494458?style=flat" alt="Deutsch" height="24"></a>
</p>

<a name="install"></a>

## Installer des extensions

Ouvrez **Paramètres → Extensions → Découvrir**, choisissez une extension et vérifiez ses autorisations. Le catalogue filtre les résultats selon le système et l’architecture. Les nouvelles extensions sont activées à l’installation.

Vous pouvez aussi déposer un fichier `.opplugin` de confiance dans le lecteur ou les paramètres, puis confirmer l’installation après avoir examiné l’aperçu. Les extensions sont distribuées séparément.

[OpenPlayer](https://github.com/AreChen/OpenPlayer/releases/latest) · [.opplugin](https://github.com/AreChen/openplayer-plugins/releases/latest) · [Guide de création des paquets](../../native/README.md)

## Catalogue des extensions

Ces 11 extensions nécessitent **OpenPlayer 3.6.0 ou une version ultérieure**. « Toutes » couvre Windows x64, macOS sur Intel et Apple Silicon, et Linux x64 et ARM64. Sous Linux, les extensions prennent en charge ARM64 et les paquets officiels du lecteur ciblent x64. Sélectionnez une extension pour consulter sa Skill.

| Extension | Utilisation | Plateformes et prérequis | Exemple d’outil IA |
| --- | --- | --- | --- |
| [Médiathèque](../../native/media-library/skills/media-library/SKILL.md) | Indexez les dossiers autorisés et les bibliothèques connectées, trouvez des films et des épisodes, corrigez les correspondances TMDB et reprenez la lecture. | Toutes | `search` |
| [Flux réseau](../../native/catalog/v3/network-stream/SKILL.md) | Ouvrez et lisez un contenu multimédia à partir d’une URL réseau. | Toutes | `open` |
| [Chaînes IPTV](../../native/catalog/v3/iptv/SKILL.md) | Chargez une liste M3U, parcourez les groupes et changez de flux en direct. | Toutes<br>M3U | `search` |
| [Mosaïque de flux](../../native/catalog/v3/multi-stream-wall/SKILL.md) | Regardez jusqu’à 16 vidéos locales et flux en direct à la fois. Choisissez une source audio ou synchronisez la lecture locale. | Toutes | `focus` |
| [Sous-titres par IA](../../native/catalog/v3/ai-subtitles/SKILL.md) | Transcrivez l’audio sur votre appareil, traduisez les sous-titres avec Responses et exportez des fichiers SRT bilingues. | Toutes<br>Modèle vocal | `recognize` |
| [Mise en forme des sous-titres](../../native/catalog/v3/subtitle-typography/SKILL.md) | Réglez la police, les couleurs, la position et le style dans le panneau « Pistes et sous-titres ». | Toutes | `scale` |
| [Captures et enregistrement](../../native/catalog/v3/capture-tools/SKILL.md) | Capturez des images de la vidéo et enregistrez le contenu en cours de lecture en choisissant le conteneur et le codec vidéo. | Toutes | `screenshot` |
| [Export vidéo](../../native/catalog/v3/segment-export/SKILL.md) | Exportez la vidéo entière ou un extrait au format MP4, MKV, GIF ou WebP animé. | Toutes<br>FFmpeg | `export` |
| [Génération d’images LSFG4](../../native/gpu/lsfg4/skills/lsfg4/SKILL.md) | Interpolez les images d’une vidéo SDR avec LSFG4-VK et la version 27515791 de Lossless Scaling installée. | Windows x64<br>Vulkan + Lossless Scaling | `set` |
| [Génération d’images XeFG](../../native/catalog/v3/xefg/SKILL.md) | Réglez la génération d’images CUDA XeMFG et son multiplicateur sous Windows x64. | Windows x64<br>CUDA + XeMFG | `set` |
| [DLSS NR](../../native/catalog/v3/dlssnr/SKILL.md) | Réglez le rendu neuronal DLSS et comparez le résultat à l’image d’origine. | Windows x64<br>NVIDIA RTX + NGX | `set` |

La reconnaissance vocale locale utilise le CPU ou CUDA sous Windows, le CPU ou Metal sous macOS et le CPU sous Linux. Le modèle se télécharge séparément. Les effets vidéo exigent un matériel compatible et les composants indiqués.

## Assistants IA

L’accès IA est désactivé par défaut. Activez-le dans **Paramètres → Accès IA**, puis choisissez Codex, Claude Code, OpenCode ou Pi. Pi nécessite un adaptateur MCP compatible.

> Lis les sous-titres de cet épisode et résume-le avec des repères temporels.

> Agrandis les sous-titres de cette vidéo à 125 %.

Chaque extension fournit une Skill et des outils. Consultez les extensions actives avec `plugin_list` et appelez leurs outils avec `plugin_call`.

Les assistants connectés peuvent accéder aux médias locaux et à l’historique. Le client peut envoyer du contenu à un modèle distant. [MCP & Agent Skills](https://github.com/AreChen/OpenPlayer/blob/main/docs/architecture/control-3.md)

## Développement

Partez d’un manifeste du dossier `native/`. Déclarez les plateformes, les autorisations et les fonctions IA, puis testez le paquet dans un profil distinct du lecteur.

[Rust SDK 3](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md) · [Plugin CLI](https://github.com/AreChen/OpenPlayer/tree/main/tools/plugin-cli) · [Guide de compilation](../../native/README.md) · [GPU](../../native/gpu/README.md) · [Issues](https://github.com/AreChen/openplayer-plugins/issues)

## Contributeurs

<a href="https://github.com/AreChen/openplayer-plugins/graphs/contributors"><img src="https://contrib.rocks/image?repo=AreChen/openplayer-plugins" alt="Contributeurs"></a>

[Tous les contributeurs](https://github.com/AreChen/openplayer-plugins/graphs/contributors) · [Participer à la traduction](../../native/catalog/locales) · [contrib.rocks](https://contrib.rocks/)

<a name="stars"></a>

## Évolution des étoiles

<a href="https://www.star-history.com/?repos=AreChen%2Fopenplayer-plugins&amp;type=date&amp;legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left&amp;theme=dark">
    <img src="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left" width="720" alt="Évolution des étoiles · AreChen/openplayer-plugins">
  </picture>
</a>

## Licence

[MIT](../../LICENSE)
