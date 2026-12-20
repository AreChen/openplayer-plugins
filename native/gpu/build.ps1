#requires -Version 7.0
param([switch]$Lsfg4, [string]$Player = "$PSScriptRoot/../../../OpenPlayer", [string]$Out = "$PSScriptRoot/target/packages")
$ErrorActionPreference = 'Stop'
$source = (Resolve-Path "$Player/crates/openplayer-plugin-sdk").Path
$sdk = New-Item -ItemType Directory -Path "$PSScriptRoot/sdk" -Force
Copy-Item "$source/src" $sdk.FullName -Recurse -Force
$manifest = (Get-Content "$source/Cargo.toml" -Raw).Split('[[example]]')[0].Replace('edition.workspace = true','edition = "2024"').Replace('license.workspace = true','license = "MIT"')
Set-Content "$sdk/Cargo.toml" ($manifest + "`n[workspace]") -Encoding utf8NoBOM
$old = $env:RUSTFLAGS
$oldTarget = $env:CARGO_TARGET_DIR
try {
    $env:RUSTFLAGS = '-Ctarget-feature=+crt-static'
    $env:CARGO_TARGET_DIR = "$PSScriptRoot/target"
    cargo build --locked --release --manifest-path "$PSScriptRoot/Cargo.toml"
    if ($LASTEXITCODE) { throw 'Provider build failed' }
    New-Item -ItemType Directory -Force -Path $Out | Out-Null
    if ($Lsfg4) {
        cargo build --locked --release -p openplayer-lsfg4 --manifest-path "$PSScriptRoot/Cargo.toml"
        if ($LASTEXITCODE) { throw 'LSFG4 provider build failed' }
        Copy-Item "$PSScriptRoot/target/release/openplayer_lsfg4.dll" "$Out/lsfg4.dll" -Force
    }
    foreach ($name in 'dlssnr','xefg','example') {
        Copy-Item "$PSScriptRoot/target/release/openplayer_$name.dll" "$Out/$name.dll" -Force
        $manifestPath = if ($name -eq 'example') { "$PSScriptRoot/example/manifest.json" } else { "$PSScriptRoot/../catalog/src/$name.opplugin.json" }
        Copy-Item $manifestPath "$Out/$name.opplugin.json" -Force
    }
} finally {
    $env:RUSTFLAGS=$old
    $env:CARGO_TARGET_DIR=$oldTarget
}
