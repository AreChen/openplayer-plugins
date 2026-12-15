Unicode true
!include "MUI2.nsh"
Name "OpenPlayer AI Subtitles"
OutFile "${INSTALLER}"
RequestExecutionLevel user
SetCompressor /SOLID lzma
InstallDir "$APPDATA\dev.openplayer.app\storage"
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TEXT "$(FinishMessage)"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"
LangString FinishMessage ${LANG_ENGLISH} "Restart OpenPlayer or rescan plugins, then enable AI Subtitles under Settings > Plugins."
LangString FinishMessage ${LANG_SIMPCHINESE} "重启 OpenPlayer 或重新扫描插件，然后在设置里的插件中心启用 AI 实时字幕。"

Section "AI Subtitles"
  SetShellVarContext current
  SetOutPath "$INSTDIR\plugins\package-dev.openplayer.ai.subtitles"
  File /oname=plugin.exe "${WORKER}"
  File /oname=plugin.opplugin.json "${MANIFEST}"
  !ifdef SPEECH_KIT
    SetOutPath "$INSTDIR\speech\cpu"
    File "${SPEECH_KIT}\ggml-base.dll"
    File "${SPEECH_KIT}\ggml-cpu-alderlake.dll"
    File "${SPEECH_KIT}\ggml-cpu-cannonlake.dll"
    File "${SPEECH_KIT}\ggml-cpu-cascadelake.dll"
    File "${SPEECH_KIT}\ggml-cpu-haswell.dll"
    File "${SPEECH_KIT}\ggml-cpu-icelake.dll"
    File "${SPEECH_KIT}\ggml-cpu-sandybridge.dll"
    File "${SPEECH_KIT}\ggml-cpu-skylakex.dll"
    File "${SPEECH_KIT}\ggml-cpu-sse42.dll"
    File "${SPEECH_KIT}\ggml-cpu-x64.dll"
    File "${SPEECH_KIT}\ggml.dll"
    File "${SPEECH_KIT}\model-license"
    File "${SPEECH_KIT}\runtime-license"
    File "${SPEECH_KIT}\whisper-cli.exe"
    File "${SPEECH_KIT}\whisper.dll"
    File "${SPEECH_CRT}\msvcp140.dll"
    File "${SPEECH_CRT}\vcruntime140.dll"
    File "${SPEECH_CRT}\vcruntime140_1.dll"
    File "${SPEECH_OMP}\vcomp140.dll"

    SetOutPath "$INSTDIR\speech"
    SetOverwrite off
    File "${SPEECH_KIT}\ggml-tiny-q5_1.bin"
    SetOverwrite on
  !endif
SectionEnd
