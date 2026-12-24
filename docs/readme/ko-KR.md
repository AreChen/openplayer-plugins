<p align="center">
  <a href="https://github.com/AreChen/OpenPlayer"><img src="../../docs/assets/readme/openplayer-orbit.webp" alt="OpenPlayer" width="100%"></a>
</p>

<h1 align="center">OpenPlayer Plugins</h1>

<p align="center">
  <strong>OpenPlayer 공식 플러그인으로 미디어 라이브러리, 실시간 자막, GPU 화질 개선 기능을 추가하세요.</strong>
</p>

<p align="center">
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/v/release/AreChen/openplayer-plugins?sort=semver&amp;display_name=tag&amp;label=release&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=github&amp;logoColor=white" alt="Release"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/releases/latest"><img src="https://img.shields.io/github/downloads/AreChen/openplayer-plugins/total?label=downloads&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Downloads"></a>
  <a href="#stars"><img src="https://img.shields.io/github/stars/AreChen/openplayer-plugins?label=stars&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7" alt="Stars"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/AreChen/openplayer-plugins/release.yml?branch=main&amp;label=CI&amp;style=flat-square&amp;labelColor=302B3D&amp;color=7753B7&amp;logo=githubactions&amp;logoColor=white" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-7753B7?style=flat-square&amp;labelColor=302B3D" alt="MIT"></a>
</p>

<p align="center">
  <a href="#install"><img src="https://img.shields.io/badge/%ED%94%8C%EB%9F%AC%EA%B7%B8%EC%9D%B8_%EC%84%A4%EC%B9%98-7652C5?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="플러그인 설치"></a>
  <a href="https://github.com/AreChen/OpenPlayer"><img src="https://img.shields.io/badge/OpenPlayer-292436?style=for-the-badge&amp;logo=homepage&amp;logoColor=white" alt="OpenPlayer"></a>
  <a href="https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md"><img src="https://img.shields.io/badge/SDK-292436?style=for-the-badge&amp;logo=readthedocs&amp;logoColor=white" alt="SDK"></a>
  <a href="https://github.com/AreChen/openplayer-plugins/issues"><img src="https://img.shields.io/badge/%EB%AC%B8%EC%A0%9C_%EC%8B%A0%EA%B3%A0-292436?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="문제 신고"></a>
</p>

<p align="center">
  <a href="../../README.md"><img src="https://img.shields.io/badge/English-494458?style=flat" alt="English" height="24"></a>
  <a href="../../README.zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-494458?style=flat" alt="简体中文" height="24"></a>
  <a href="../../docs/readme/zh-Hant.md"><img src="https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-494458?style=flat" alt="繁體中文" height="24"></a>
  <a href="../../docs/readme/ja-JP.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-494458?style=flat" alt="日本語" height="24"></a>
  <img src="https://img.shields.io/badge/%E2%9C%93_%ED%95%9C%EA%B5%AD%EC%96%B4-7753C5?style=flat" alt="✓ 한국어" height="24">
  <a href="../../docs/readme/es-ES.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-494458?style=flat" alt="Español" height="24"></a>
  <a href="../../docs/readme/pt-BR.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs_%28Brasil%29-494458?style=flat" alt="Português (Brasil)" height="24"></a>
  <a href="../../docs/readme/fr-FR.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-494458?style=flat" alt="Français" height="24"></a>
  <a href="../../docs/readme/de-DE.md"><img src="https://img.shields.io/badge/Deutsch-494458?style=flat" alt="Deutsch" height="24"></a>
</p>

<a name="install"></a>

## 플러그인 설치

**설정 → 플러그인 → 둘러보기**에서 플러그인을 선택하고 권한을 확인하세요. 운영체제와 프로세서 아키텍처에 맞는 플러그인이 표시되며 새로 설치하면 기본적으로 활성화됩니다.

신뢰할 수 있는 `.opplugin` 파일을 재생 창이나 설정 창에 끌어다 놓고 미리 보기를 확인한 뒤 설치할 수도 있습니다. 플러그인은 플레이어와 별도로 배포됩니다.

[OpenPlayer](https://github.com/AreChen/OpenPlayer/releases/latest) · [.opplugin](https://github.com/AreChen/openplayer-plugins/releases/latest) · [패키지 제작 가이드](../../native/README.md)

## 플러그인 목록

아래 11개 플러그인은 **OpenPlayer 3.6.0 이상**에서 작동합니다. ‘공통’은 Windows x64, macOS Intel 및 Apple Silicon, Linux x64 및 ARM64를 뜻합니다. Linux ARM64는 플러그인 지원 범위이며 공식 Linux 플레이어는 x64용입니다. 이름을 누르면 해당 Skill이 열립니다.

| 플러그인 | 활용 방법 | 플랫폼과 요구 사항 | AI 도구 예시 |
| --- | --- | --- | --- |
| [미디어 라이브러리](../../native/media-library/skills/media-library/SKILL.md) | 허용된 폴더와 연결된 라이브러리를 색인하고 영화와 에피소드를 찾거나 TMDB 매칭을 수정하고 이어서 재생합니다. | 공통 | `search` |
| [네트워크 스트림](../../native/catalog/v3/network-stream/SKILL.md) | 네트워크 URL로 미디어를 열고 재생합니다. | 공통 | `open` |
| [IPTV 채널](../../native/catalog/v3/iptv/SKILL.md) | M3U 목록을 불러와 그룹을 탐색하고 실시간 방송을 전환합니다. | 공통<br>M3U | `search` |
| [다중 스트림 화면](../../native/catalog/v3/multi-stream-wall/SKILL.md) | 로컬 동영상과 실시간 방송을 최대 16개까지 동시에 시청합니다. 오디오 소스를 선택하거나 로컬 동영상 재생을 동기화할 수 있습니다. | 공통 | `focus` |
| [AI 자막](../../native/catalog/v3/ai-subtitles/SKILL.md) | 기기에서 음성을 텍스트로 변환하고 Responses로 자막을 번역한 뒤 이중 언어 SRT 파일로 내보냅니다. | 공통<br>음성 모델 | `recognize` |
| [자막 서식](../../native/catalog/v3/subtitle-typography/SKILL.md) | 트랙 및 자막 패널에서 글꼴, 색상, 위치와 스타일을 조정합니다. | 공통 | `scale` |
| [스크린샷 및 녹화](../../native/catalog/v3/capture-tools/SKILL.md) | 영상의 한 장면을 저장하거나 컨테이너 형식과 비디오 코덱을 선택해 현재 미디어를 녹화합니다. | 공통 | `screenshot` |
| [동영상 내보내기](../../native/catalog/v3/segment-export/SKILL.md) | 동영상 전체 또는 선택한 구간을 MP4, MKV, GIF 또는 애니메이션 WebP로 내보냅니다. | 공통<br>FFmpeg | `export` |
| [LSFG4 프레임 생성](../../native/gpu/lsfg4/skills/lsfg4/SKILL.md) | LSFG4-VK와 설치된 Lossless Scaling 빌드 27515791로 SDR 동영상의 프레임을 보간합니다. | Windows x64<br>Vulkan + Lossless Scaling | `set` |
| [XeFG 프레임 생성](../../native/catalog/v3/xefg/SKILL.md) | Windows x64에서 CUDA XeMFG 프레임 생성과 배율을 조정합니다. | Windows x64<br>CUDA + XeMFG | `set` |
| [DLSS NR](../../native/catalog/v3/dlssnr/SKILL.md) | DLSS 뉴럴 렌더링을 조정하고 결과를 원본 프레임과 비교합니다. | Windows x64<br>NVIDIA RTX + NGX | `set` |

로컬 음성 인식은 Windows에서 CPU 또는 CUDA, macOS에서 CPU 또는 Metal, Linux에서 CPU를 사용합니다. 음성 모델은 별도로 다운로드하세요. 화질 개선에는 호환 하드웨어와 표에 명시된 런타임이 필요합니다.

## AI 도우미

AI 접근은 기본적으로 꺼져 있습니다. **설정 → AI 접근**에서 켠 다음 Codex, Claude Code, OpenCode 또는 Pi를 선택하세요. Pi에는 호환되는 MCP 어댑터가 필요합니다.

> 이번 회차의 자막을 읽고 타임스탬프와 함께 요약해 줘.

> 이 동영상의 자막 크기를 125%로 키워 줘.

모든 플러그인은 Skill과 도구를 제공합니다. `plugin_list`로 활성화된 플러그인을 확인하고 `plugin_call`로 도구를 호출하세요.

연결된 도우미는 로컬 미디어와 재생 기록에 접근할 수 있습니다. 클라이언트에서 콘텐츠를 클라우드 모델로 보낼 수 있습니다. [MCP & Agent Skills](https://github.com/AreChen/OpenPlayer/blob/main/docs/architecture/control-3.md)

## 개발과 기여

`native/`의 매니페스트에서 시작하세요. 지원 플랫폼과 권한, AI 기능을 선언한 뒤 별도의 플레이어 프로필에서 패키지를 테스트하세요.

[Rust SDK 3](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/native-sdk.md) · [Plugin CLI](https://github.com/AreChen/OpenPlayer/tree/main/tools/plugin-cli) · [빌드 가이드](../../native/README.md) · [GPU](../../native/gpu/README.md) · [Issues](https://github.com/AreChen/openplayer-plugins/issues)

## 기여자

<a href="https://github.com/AreChen/openplayer-plugins/graphs/contributors"><img src="https://contrib.rocks/image?repo=AreChen/openplayer-plugins" alt="기여자"></a>

[모든 기여자](https://github.com/AreChen/openplayer-plugins/graphs/contributors) · [번역 참여](../../native/catalog/locales) · [contrib.rocks](https://contrib.rocks/)

<a name="stars"></a>

## 스타 수 추이

<a href="https://www.star-history.com/?repos=AreChen%2Fopenplayer-plugins&amp;type=date&amp;legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left&amp;theme=dark">
    <img src="https://api.star-history.com/chart?repos=AreChen/openplayer-plugins&amp;type=date&amp;legend=top-left" width="720" alt="스타 수 추이 · AreChen/openplayer-plugins">
  </picture>
</a>

## 라이선스

[MIT](../../LICENSE)
