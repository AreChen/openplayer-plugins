#requires -Version 7.0
param(
    [string]$Player = "$PSScriptRoot/../../../OpenPlayer",
    [string]$Out = "$PSScriptRoot/target/packages"
)
$ErrorActionPreference = 'Stop'
$Player = (Resolve-Path -LiteralPath $Player).Path
& "$PSScriptRoot/prepare.ps1" -Player $Player
$cli = Join-Path $Player 'target/debug/openplayer-plugin.exe'
if (!(Test-Path -LiteralPath $cli)) {
    throw "Build the 2.4 CLI with cargo build --locked -p openplayer-plugin in $Player"
}
$dest = (New-Item -ItemType Directory -Path $Out -Force).FullName
foreach ($plugin in 'multi-stream-wall') {
    $source = Join-Path $PSScriptRoot $plugin
    $version = (Get-Content "$source/manifest.json" -Raw | ConvertFrom-Json).version
    $build = Join-Path $dest ('.build-' + [guid]::NewGuid())
    & $cli package $source $build
    if ($LASTEXITCODE) { throw "Could not build $plugin" }
    $file = Join-Path $build "$plugin-$version.opplugin"
    $zip = [IO.Compression.ZipFile]::Open($file, 'Create')
    try {
        foreach ($ext in 'opplugin.json', 'wasm') {
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, "$build/$plugin.$ext", "plugin.$ext")
        }
    } finally { $zip.Dispose() }
    & $cli check $file
    if ($LASTEXITCODE) { throw "Invalid package for $plugin" }
    Copy-Item -LiteralPath $file -Destination $dest -Force
    Get-FileHash -LiteralPath (Join-Path $dest "$plugin-$version.opplugin")
}
