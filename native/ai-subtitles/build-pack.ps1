[CmdletBinding()]
param(
    [string]$Makensis = 'makensis.exe',
    [string]$Worker = "$PSScriptRoot/target/release/ai-subtitles.exe",
    [string]$Output = "$PSScriptRoot/target/packages",
    [string]$SpeechKit
)
$ErrorActionPreference = 'Stop'
$manifest = Join-Path $PSScriptRoot 'manifest.json'
$version = (Get-Content -LiteralPath $manifest -Raw | ConvertFrom-Json).version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid version' }
$dest = New-Item -ItemType Directory -Force -Path $Output
$arguments = @("/DWORKER=$((Resolve-Path -LiteralPath $Worker).Path)", "/DMANIFEST=$manifest")
$variant = if ($SpeechKit) { 'Offline' } else { 'Text' }
if ($SpeechKit) {
    $kit = (Resolve-Path -LiteralPath $SpeechKit).Path
    foreach ($line in Get-Content "$PSScriptRoot/speech-kit.sha256") {
        $digest, $filename = $line -split '  ', 2
        if ((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $kit $filename)).Hash -ne $digest) {
            throw "Invalid speech kit file $filename"
        }
    }
    $arguments += "/DSPEECH_KIT=$kit"
    # Use the x64 app-local redistributables that ship with the MSVC toolchain.
    $roots = @($env:ProgramFiles, ${env:ProgramFiles(x86)}) | Where-Object { $_ }
    $candidates = foreach ($rootDir in $roots) {
        Get-Item "$rootDir/Microsoft Visual Studio/*/*/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT/msvcp140.dll" -ErrorAction SilentlyContinue
    }
    $crt = $candidates | Where-Object {
        Test-Path -LiteralPath (Join-Path ($_.Directory.FullName -replace '\.CRT$', '.OpenMP') 'vcomp140.dll')
    } | Sort-Object { [version]$_.Directory.Parent.Parent.Name } -Descending | Select-Object -First 1
    if (!$crt) { throw 'Install Visual Studio x64 C++ redistributable files for the speech kit.' }
    $redist = $crt.Directory.FullName
    $openmp = $redist -replace '\.CRT$', '.OpenMP'
    $arguments += "/DSPEECH_CRT=$redist", "/DSPEECH_OMP=$openmp"
}

$installer = Join-Path $dest.FullName "OpenPlayer-AI-Subtitles-$variant-$version-x64.exe"
& $Makensis @arguments "/DINSTALLER=$installer" (Join-Path $PSScriptRoot 'install.nsi')
if ($LASTEXITCODE) { throw "NSIS failed ($LASTEXITCODE)" }
Get-Item -LiteralPath $installer
