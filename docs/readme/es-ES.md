<p align="center">
  <a href="https://github.com/AreChen/OpenPlayer"><img src="../../docs/assets/readme/openplayer-orbit.webp" alt="OpenPlayer" width="100%"></a>
</p>

<h1 align="center">OpenPlayer Plugins</h1>

<p align="center">
  <strong>Plugins oficiales de OpenPlayer para gestionar tu biblioteca, generar subtítulos en directo y mejorar el vídeo con la GPU.</strong>
</p>

<p align="center">
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/v/release/AreChen/openplayer-plugins?sort=semver&amp;display_name=tag&amp;label=release&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=github&amp;logoColor=white" alt="Release"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/downloads/AreChen/openplayer-plugins/total?label=downloads&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Downloads"></a>
  <a href="#stars"><img src="https://img.shields.io/github/stars/AreChen/openplayer-plugins?label=stars&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Stars"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/AreChen/openplayer-plugins/release.yml?branch=main&amp;label=CI&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=githubactions&amp;logoColor=white" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-7753B7?style=flat-square&amp;labelColor=302B3D" alt="MIT"></a>
</p>

<p align="center">
  <a href="#install"><img src="https://img.shields.io/badge/Instalar_plugins-7652C5?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="Instalar plugins"></a>
  <a href="https://github.com/AreChen/OpenPlayer"><img src="https://img.shields.io/badge/OpenPlayer-292436?style=for-the-badge&amp;logo=homepage&amp;logoColor=white" alt="OpenPlayer"></a>
  <a href="https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md"><img src="https://img.shields.io/badge/SDK-292436?style=for-the-badge&amp;logo=readthedocs&amp;logoColor=white" alt="SDK"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/issues"><img src="https://img.shields.io/badge/Incidencias-292436?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="Incidencias"></a>
</p>

<p align="center">
  <a href="../../README.md"><img src="https://img.shields.io/badge/English-494458?style=flat" alt="English" height="24"></a>
  <a href="../../README.zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-494458?style=flat" alt="简体中文" height="24"></a>
  <a href="../../docs/readme/zh-Hant.md"><img src="https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-494458?style=flat" alt="繁體中文" height="24"></a>
  <a href="../../docs/readme/ja-JP.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-494458?style=flat" alt="日本語" height="24"></a>
  <a href="../../docs/readme/ko-KR.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-494458?style=flat" alt="한국어" height="24"></a>
  <img src="https://img.shields.io/badge/%E2%9C%93_Espa%C3%B1ol-7753C5?style=flat" alt="✓ Español" height="24">
  <a href="../../docs/readme/pt-BR.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs_%28Brasil%29-494458?style=flat" alt="Português (Brasil)" height="24"></a>
  <a href="../../docs/readme/fr-FR.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-494458?style=flat" alt="Français" height="24"></a>
  <a href="../../docs/readme/de-DE.md"><img src="https://img.shields.io/badge/Deutsch-494458?style=flat" alt="Deutsch" height="24"></a>
</p>

<a name="install"></a>

## Instalar plugins

Abre **Ajustes → Plugins → Descubrir**, elige un plugin y revisa los permisos. El catálogo filtra los resultados según el sistema y la arquitectura. Los plugins nuevos se activan al instalarlos.

También puedes arrastrar un archivo `.opplugin` de confianza a la ventana de reproducción o de ajustes y confirmar la vista previa. Los plugins se distribuyen por separado.

[OpenPlayer](https://github.com/AreChen/OpenPlayer/releases/latest) · [.opplugin](https://github.com/AreChen/openplayer-plugins/releases/latest) · [Guía de empaquetado](../../native/README.md)

## Catálogo de plugins

Estos 11 plugins requieren **OpenPlayer 3.6.0 o posterior**. «Todas» incluye Windows x64, macOS con Intel o Apple Silicon y Linux x64 y ARM64. En Linux, los plugins admiten ARM64 y el reproductor oficial se distribuye para x64. Pulsa el nombre de un plugin para abrir su Skill.

| Plugin | Qué puedes hacer | Plataformas y requisitos | Ejemplo de herramienta de IA |
| --- | --- | --- | --- |
| [Biblioteca multimedia](../../native/media-library/skills/media-library/SKILL.md) | Indexa carpetas autorizadas y bibliotecas conectadas, busca películas y episodios, corrige coincidencias de TMDB y reanuda la reproducción. | Todas | `search` |
| [Transmisión en red](../../native/catalog/v3/network-stream/SKILL.md) | Abre y reproduce contenido multimedia desde una URL de red. | Todas | `open` |
| [Canales IPTV](../../native/catalog/v3/iptv/SKILL.md) | Carga una lista M3U, explora los grupos y cambia de transmisión en directo. | Todas<br>M3U | `search` |
| [Mosaico de transmisiones](../../native/catalog/v3/multi-stream-wall/SKILL.md) | Ve hasta 16 vídeos locales y transmisiones en directo a la vez. Elige una fuente de audio o sincroniza la reproducción local. | Todas | `focus` |
| [Subtítulos con IA](../../native/catalog/v3/ai-subtitles/SKILL.md) | Transcribe audio en tu dispositivo, traduce subtítulos con Responses y exporta archivos SRT bilingües. | Todas<br>Modelo de voz | `recognize` |
| [Formato de subtítulos](../../native/catalog/v3/subtitle-typography/SKILL.md) | Ajusta la fuente, los colores, la posición y el estilo en el panel «Pistas y subtítulos». | Todas | `scale` |
| [Capturas y grabación](../../native/catalog/v3/capture-tools/SKILL.md) | Guarda fotogramas y graba el contenido actual con el formato de contenedor y el códec de vídeo que elijas. | Todas | `screenshot` |
| [Exportar vídeo](../../native/catalog/v3/segment-export/SKILL.md) | Exporta el vídeo completo o un fragmento como MP4, MKV, GIF o WebP animado. | Todas<br>FFmpeg | `export` |
| [Generación de fotogramas LSFG4](../../native/gpu/lsfg4/skills/lsfg4/SKILL.md) | Interpola fotogramas de vídeo SDR con LSFG4-VK y la compilación 27515791 de Lossless Scaling instalada. | Windows x64<br>Vulkan + Lossless Scaling | `set` |
| [Generación de fotogramas XeFG](../../native/catalog/v3/xefg/SKILL.md) | Configura la generación de fotogramas de CUDA XeMFG y su multiplicador en Windows x64. | Windows x64<br>CUDA + XeMFG | `set` |
| [DLSS NR](../../native/catalog/v3/dlssnr/SKILL.md) | Ajusta el renderizado neuronal de DLSS y compara el resultado con el fotograma original. | Windows x64<br>NVIDIA RTX + NGX | `set` |

El reconocimiento local usa CPU o CUDA en Windows, CPU o Metal en macOS y CPU en Linux. El modelo se descarga por separado. Los efectos de vídeo requieren hardware compatible y los componentes indicados.

## Asistentes de IA

El acceso de IA está desactivado de forma predeterminada. Actívalo en **Ajustes → Acceso a IA** y elige Codex, Claude Code, OpenCode o Pi. Pi necesita un adaptador MCP compatible.

> Lee los subtítulos de este episodio y resúmelo con marcas de tiempo.

> Amplía los subtítulos de este vídeo al 125 %.

Cada plugin ofrece una Skill y herramientas. Consulta los plugins activos con `plugin_list` y llama a sus herramientas con `plugin_call`.

Los asistentes conectados pueden acceder a los archivos locales y al historial. El cliente puede enviar contenido a un modelo en la nube. [MCP & Agent Skills](https://github.com/AreChen/OpenPlayer/blob/main/docs/architecture/control-3.md)

## Desarrollo

Toma como ejemplo un manifiesto de `native/`. Declara las plataformas, los permisos y las funciones de IA. Prueba el paquete en un perfil independiente del reproductor.

[Rust SDK 3](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md) · [Plugin CLI](https://github.com/AreChen/OpenPlayer/tree/main/tools/plugin-cli) · [Guía de compilación](../../native/README.md) · [GPU](../../native/gpu/README.md) · [Issues](https://github.com/AreChen/openplayer-plugins/issues)

## Colaboradores

<a href="https://github.com/AreChen/openplayer-plugins/graphs/contributors"><img src="https://contrib.rocks/image?repo=AreChen/openplayer-plugins" alt="Colaboradores"></a>

[Todos los colaboradores](https://github.com/AreChen/openplayer-plugins/graphs/contributors) · [Ayuda a traducir](../../native/catalog/locales) · [contrib.rocks](https://contrib.rocks/)

<a name="stars"></a>

## Evolución de las estrellas

<a href="https://www.star-history.com/?repos=AreChen%2Fopenplayer-plugins&amp;type=date&amp;legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left&amp;theme=dark">
    <img src="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left" width="720" alt="Evolución de las estrellas · AreChen/openplayer-plugins">
  </picture>
</a>

## Licencia

[MIT](../../LICENSE)
