<p align="center">
  <a href="https://github.com/AreChen/OpenPlayer"><img src="../../docs/assets/readme/openplayer-orbit.webp" alt="OpenPlayer" width="100%"></a>
</p>

<h1 align="center">OpenPlayer Plugins</h1>

<p align="center">
  <strong>Plugins oficiais do OpenPlayer para organizar a biblioteca, gerar legendas ao vivo e melhorar a imagem com a GPU.</strong>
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
  <a href="https://github.com/AreChen/openplayer-plugins/issues"><img src="https://img.shields.io/badge/Relatar_problema-292436?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="Relatar problema"></a>
</p>

<p align="center">
  <a href="../../README.md"><img src="https://img.shields.io/badge/English-494458?style=flat" alt="English" height="24"></a>
  <a href="../../README.zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-494458?style=flat" alt="简体中文" height="24"></a>
  <a href="../../docs/readme/zh-Hant.md"><img src="https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-494458?style=flat" alt="繁體中文" height="24"></a>
  <a href="../../docs/readme/ja-JP.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-494458?style=flat" alt="日本語" height="24"></a>
  <a href="../../docs/readme/ko-KR.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-494458?style=flat" alt="한국어" height="24"></a>
  <a href="../../docs/readme/es-ES.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-494458?style=flat" alt="Español" height="24"></a>
  <img src="https://img.shields.io/badge/%E2%9C%93_Portugu%C3%AAs_%28Brasil%29-7753C5?style=flat" alt="✓ Português (Brasil)" height="24">
  <a href="../../docs/readme/fr-FR.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-494458?style=flat" alt="Français" height="24"></a>
  <a href="../../docs/readme/de-DE.md"><img src="https://img.shields.io/badge/Deutsch-494458?style=flat" alt="Deutsch" height="24"></a>
</p>

<a name="install"></a>

## Instalar plugins

Abra **Configurações → Plugins → Descobrir**, escolha um plugin e confira as permissões. O catálogo filtra os resultados por sistema e arquitetura. Os novos plugins são ativados na instalação.

Você também pode arrastar um arquivo `.opplugin` de confiança para a janela de reprodução ou de configurações e confirmar a prévia. Os plugins são distribuídos separadamente.

[OpenPlayer](https://github.com/AreChen/OpenPlayer/releases/latest) · [.opplugin](https://github.com/AreChen/openplayer-plugins/releases/latest) · [Guia de empacotamento](../../native/README.md)

## Catálogo de plugins

Estes 11 plugins exigem **OpenPlayer 3.6.0 ou posterior**. “Todas” inclui Windows x64, macOS com Intel ou Apple Silicon e Linux x64 e ARM64. No Linux, os plugins aceitam ARM64 e os pacotes oficiais do player são para x64. Clique no nome de um plugin para ver sua Skill.

| Plugin | Como usar | Plataformas e requisitos | Exemplo de ferramenta de IA |
| --- | --- | --- | --- |
| [Biblioteca de mídia](../../native/media-library/skills/media-library/SKILL.md) | Indexe pastas autorizadas e bibliotecas conectadas, encontre filmes e episódios, corrija correspondências do TMDB e continue a reprodução. | Todas | `search` |
| [Transmissão em rede](../../native/catalog/v3/network-stream/SKILL.md) | Abra e reproduza mídia a partir de uma URL de rede. | Todas | `open` |
| [Canais IPTV](../../native/catalog/v3/iptv/SKILL.md) | Carregue uma lista M3U, explore os grupos e alterne entre transmissões ao vivo. | Todas<br>M3U | `search` |
| [Mosaico de transmissões](../../native/catalog/v3/multi-stream-wall/SKILL.md) | Assista a até 16 vídeos locais e transmissões ao vivo ao mesmo tempo. Escolha uma fonte de áudio ou sincronize a reprodução local. | Todas | `focus` |
| [Legendas com IA](../../native/catalog/v3/ai-subtitles/SKILL.md) | Transcreva o áudio no dispositivo, traduza legendas com o Responses e exporte arquivos SRT bilíngues. | Todas<br>Modelo de voz | `recognize` |
| [Formatação de legendas](../../native/catalog/v3/subtitle-typography/SKILL.md) | Ajuste a fonte, as cores, a posição e o estilo no painel de faixas e legendas. | Todas | `scale` |
| [Capturas e gravação](../../native/catalog/v3/capture-tools/SKILL.md) | Salve quadros do vídeo e grave a mídia atual com o formato de contêiner e o codec de vídeo de sua escolha. | Todas | `screenshot` |
| [Exportar vídeo](../../native/catalog/v3/segment-export/SKILL.md) | Exporte o vídeo inteiro ou um trecho em MP4, MKV, GIF ou WebP animado. | Todas<br>FFmpeg | `export` |
| [Geração de quadros LSFG4](../../native/gpu/lsfg4/skills/lsfg4/SKILL.md) | Interpole quadros de vídeos SDR com o LSFG4-VK e a compilação 27515791 do Lossless Scaling instalada. | Windows x64<br>Vulkan + Lossless Scaling | `set` |
| [Geração de quadros XeFG](../../native/catalog/v3/xefg/SKILL.md) | Ajuste a geração de quadros do CUDA XeMFG e o multiplicador no Windows x64. | Windows x64<br>CUDA + XeMFG | `set` |
| [DLSS NR](../../native/catalog/v3/dlssnr/SKILL.md) | Ajuste a renderização neural do DLSS e compare o resultado com o quadro original. | Windows x64<br>NVIDIA RTX + NGX | `set` |

O reconhecimento de voz local usa CPU ou CUDA no Windows, CPU ou Metal no macOS e CPU no Linux. Baixe o modelo separadamente. Os efeitos de vídeo exigem hardware compatível e os componentes indicados.

## Assistentes de IA

O acesso da IA vem desativado. Ative em **Configurações → Acesso de IA** e escolha Codex, Claude Code, OpenCode ou Pi. O Pi precisa de um adaptador MCP compatível.

> Leia as legendas deste episódio e faça um resumo com marcações de tempo.

> Aumente as legendas deste vídeo para 125%.

Cada plugin inclui uma Skill e ferramentas. Confira os plugins ativos com `plugin_list` e chame uma ferramenta com `plugin_call`.

Os assistentes conectados têm acesso à mídia local e ao histórico. O cliente pode enviar conteúdo a modelos na nuvem. [MCP & Agent Skills](https://github.com/AreChen/OpenPlayer/blob/main/docs/architecture/control-3.md)

## Desenvolvimento

Use um manifesto de `native/` como referência. Declare as plataformas, permissões e funções de IA e teste o pacote em um perfil separado do player.

[Rust SDK 3](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md) · [Plugin CLI](https://github.com/AreChen/OpenPlayer/tree/main/tools/plugin-cli) · [Guia de compilação](../../native/README.md) · [GPU](../../native/gpu/README.md) · [Issues](https://github.com/AreChen/openplayer-plugins/issues)

## Colaboradores

<a href="https://github.com/AreChen/openplayer-plugins/graphs/contributors"><img src="https://contrib.rocks/image?repo=AreChen/openplayer-plugins" alt="Colaboradores"></a>

[Todos os colaboradores](https://github.com/AreChen/openplayer-plugins/graphs/contributors) · [Ajude a traduzir](../../native/catalog/locales) · [contrib.rocks](https://contrib.rocks/)

<a name="stars"></a>

## Histórico de estrelas

<a href="https://www.star-history.com/?repos=AreChen%2Fopenplayer-plugins&amp;type=date&amp;legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left&amp;theme=dark">
    <img src="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left" width="720" alt="Histórico de estrelas · AreChen/openplayer-plugins">
  </picture>
</a>

## Licença

[MIT](../../LICENSE)
