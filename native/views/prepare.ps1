#requires -Version 7.0
param([string]$Player = "$PSScriptRoot/../../../OpenPlayer")
$ErrorActionPreference = 'Stop'
$source = (Resolve-Path "$Player/crates/openplayer-plugin-sdk").Path
$sdk = New-Item -ItemType Directory -Path "$PSScriptRoot/sdk" -Force
# Staged files may predate a cached SDK build. Mark changed inputs as new
# so Cargo also refreshes previously built Clippy and Wasm artifacts.
$srcRoot = (Get-Item "$source/src").FullName
foreach ($item in Get-ChildItem -LiteralPath $srcRoot -File -Recurse) {
    $file = Join-Path "$sdk/src" ([IO.Path]::GetRelativePath($srcRoot, $item.FullName))
    if ((Test-Path -LiteralPath $file) -and (Get-FileHash -LiteralPath $file).Hash -eq (Get-FileHash -LiteralPath $item.FullName).Hash) { continue }
    [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($file)) | Out-Null
    Copy-Item -LiteralPath $item.FullName -Destination $file -Force
    (Get-Item -LiteralPath $file).LastWriteTimeUtc = [DateTime]::UtcNow
}
$manifest = (Get-Content "$source/Cargo.toml" -Raw).Split('[[example]]')[0].Replace('edition.workspace = true','edition = "2024"').Replace('license.workspace = true','license = "MIT"')
Set-Content "$sdk/Cargo.toml" ($manifest + "`n[workspace]") -Encoding utf8NoBOM
