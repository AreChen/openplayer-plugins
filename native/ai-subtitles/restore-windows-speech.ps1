[CmdletBinding()]
param([string]$Destination = "$PSScriptRoot/target/speech")
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$stage = (New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ("openplayer-speech-" + [guid]::NewGuid().ToString("N")))).FullName
$urls = @{
    'model-license' = 'https://raw.githubusercontent.com/openai/whisper/main/LICENSE'
    'runtime-license' = 'https://raw.githubusercontent.com/ggml-org/whisper.cpp/b5907/LICENSE'
    'ggml-tiny-q5_1.bin' = 'https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-tiny-q5_1.bin'
}
try {
    $archive = "$stage/whisper-bin-x64.zip"
    Invoke-WebRequest 'https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip' -OutFile $archive
    if ((Get-FileHash -LiteralPath $archive).Hash -ne 'ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b') {
        throw 'Unexpected whisper.cpp archive'
    }
    Expand-Archive -LiteralPath $archive -DestinationPath $stage
    $files = foreach ($line in Get-Content "$PSScriptRoot/speech-kit.sha256") {
        $digest, $name = $line -split '  ', 2
        $source = "$stage/Release/$name"
        if ($urls.ContainsKey($name)) {
            Invoke-WebRequest $urls[$name] -OutFile $source
        }
        if ((Get-FileHash -LiteralPath $source).Hash -ne $digest) {
            throw "Unexpected digest for $name"
        }
        $source
    }
    $dest = New-Item -ItemType Directory -Force -Path $Destination
    Copy-Item -LiteralPath $files -Destination $dest.FullName -Force
    $dest.FullName
} finally {
    $resolved = (Resolve-Path -LiteralPath $stage).Path
    if ((Split-Path $resolved -Parent) -eq [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetTempPath()) -and
        (Split-Path $resolved -Leaf) -match '^openplayer-speech-[0-9a-f]{32}$') {
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}
