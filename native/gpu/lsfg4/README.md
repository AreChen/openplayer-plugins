# LSFG4 for OpenPlayer

This separately packaged GPL-3.0-only provider uses the [LSFG4-VK runtime](https://github.com/AreChen/LSFG4-VK) and requires OpenPlayer 3.3 on Windows x64. The runtime reads the user’s own Lossless.dll from Steam build 27515791. It is never included in the package. Keep upstream notices and corresponding source with releases.

Install Lossless Scaling on Steam or place your supported DLL in the plugin runtime folder. Local overrides take priority. The plugin checks the primary Steam directory and additional libraries. Use a Vulkan 1.2 GPU supporting Win32 external textures and timeline fences. Start with 100% optical flow and FP32, then reduce the scale or enable mixed FP16 where supported.

Build from native/gpu with MSVC, CMake 3.22 or newer, Rust and the Vulkan SDK. The build pins LSFG4-VK in CMake. Set LSFG4_SOURCE to an absolute local checkout for an offline build.

~~~powershell
./build.ps1 -Player ../../../OpenPlayer -Lsfg4
python -B ../catalog/build_v3.py target/local-lsfg4 --only lsfg4
~~~

The provider advertises only frameGeneration. It performs no network requests or pixel readback. A per-session D3D12 fence synchronizes the shared texture banks with Vulkan on the same adapter. The host owns the presentation clock, and sends a history reset on timeline changes.
