# OpenPlayer video providers

Build from Windows x64 with PowerShell 7, Rust MSVC and a checkout of OpenPlayer containing SDK 2.2. The script stages the SDK sources under ignored `sdk/` so each independent Cargo workspace can build with its lockfile.

```powershell
./build.ps1 -Player ../../../RustPlayer
cargo test --workspace --locked
cargo clippy --workspace --locked --all-targets -- -D warnings
```

Each manifest in `target/packages` goes with its matching DLL. The player embeds the two official packages for offline use. Only the example is intended for manual installation as a new plugin. Do not distribute proprietary vendor libraries with these packages.

- [example](example/src/lib.rs) returns a retained D3D12 input texture without copying it.
- [dlssnr](dlssnr/src/lib.rs) verifies the NGX runtime and manages neural rendering, including same-frame comparison.
- [xefg](xefg/src/lib.rs) wraps the swap chain, sends frame tags and markers and reports actual generation status.

The order of `videoSettings` in the catalog is part of the provider contract. Keep the DLL and manifest in sync. The [host guide](https://github.com/AreChen/OpenPlayer/blob/main/docs/plugins/video-providers.md) describes ownership, deployment and isolated smoke tests.
