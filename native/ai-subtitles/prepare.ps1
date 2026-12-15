param([string]$Player="$PSScriptRoot/../../../RustPlayer")
$ErrorActionPreference="Stop"
Copy-Item -LiteralPath "$Player/crates/openplayer-plugin-sdk/src/service.rs" -Destination "$PSScriptRoot/src/service.rs"
