[CmdletBinding()]
param(
    [string]$Worker = "$PSScriptRoot/target/release/ai-subtitles.exe",
    [string]$Output = "$PSScriptRoot/target/packages"
)
$ErrorActionPreference = 'Stop'
$manifest = Join-Path $PSScriptRoot 'manifest.json'
$version = (Get-Content -LiteralPath $manifest -Raw | ConvertFrom-Json).version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid version' }
$dest = New-Item -ItemType Directory -Force -Path $Output
$file = Join-Path $dest.FullName "OpenPlayer-AI-Subtitles-$version-windows-x64.opplugin"
$stream = [IO.File]::Create($file)
try {
    $zip = [IO.Compression.ZipArchive]::new($stream, [IO.Compression.ZipArchiveMode]::Create)
    try {
        $null = [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $manifest, 'plugin.opplugin.json')
        $null = [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, (Resolve-Path -LiteralPath $Worker).Path, 'plugin.exe')
    } finally { $zip.Dispose() }
} finally { $stream.Dispose() }
Get-Item -LiteralPath $file
