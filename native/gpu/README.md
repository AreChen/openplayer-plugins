# OpenPlayer video providers

Build from Windows x64 with PowerShell 7, Rust MSVC and a checkout of OpenPlayer containing SDK 3.3. The script stages the SDK sources under ignored `sdk/` so each independent Cargo workspace can build with its lockfile.

```powershell
./build.ps1 -Player ../../../OpenPlayer -Lsfg4
$env:RUSTFLAGS = '-Ctarget-feature=+crt-static'
cargo test --workspace --locked
cargo clippy --workspace --locked --all-targets -- -D warnings
```

Each manifest in `target/packages` goes with its matching DLL. The player loads separately installed video providers. Do not distribute proprietary vendor libraries with these packages.

- [example](example/src/lib.rs) returns a retained D3D12 input texture without copying it.
- [dlssnr](dlssnr/src/lib.rs) verifies the NGX runtime and manages neural rendering, including same-frame comparison.
- [lsfg4](lsfg4/README.md) provides 2×, 3× and 4× GPU texture sequences. Use `-Lsfg4` with the Vulkan SDK installed for workspace checks.
- [xefg](xefg/src/lib.rs) wraps the swap chain, sends frame tags and markers and reports actual generation status.

The order of `videoSettings` in the catalog is part of the provider contract. Keep the DLL and manifest in sync. The [host guide](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/video-providers.md) describes ownership, deployment and isolated smoke tests.
