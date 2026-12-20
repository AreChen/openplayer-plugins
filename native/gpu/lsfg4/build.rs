use std::{env, path::PathBuf, process::Command};
fn main() {
    for key in [
        "LSFG4_SOURCE",
        "VULKAN_SDK",
        "VULKAN_INCLUDE_DIR",
        "VULKAN_LIBRARY",
    ] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    println!("cargo:rerun-if-changed=bridge.cpp");
    println!("cargo:rerun-if-changed=CMakeLists.txt");
    if let Some(source) = env::var_os("LSFG4_SOURCE") {
        for sub in ["src", "include", "third_party", "CMakeLists.txt"] {
            println!(
                "cargo:rerun-if-changed={}",
                PathBuf::from(&source).join(sub).display()
            );
        }
    }
    let build = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("vk");
    let mut cmake = Command::new("cmake");
    cmake
        .args(["-S", ".", "-B"])
        .arg(&build)
        .args(["-A", "x64"]);
    for (key, arg) in [
        ("LSFG4_SOURCE", "FETCHCONTENT_SOURCE_DIR_FF4"),
        ("VULKAN_INCLUDE_DIR", "Vulkan_INCLUDE_DIR"),
        ("VULKAN_LIBRARY", "Vulkan_LIBRARY"),
    ] {
        if let Ok(value) = env::var(key) {
            cmake.arg(format!("-D{arg}={value}"));
        }
    }
    assert!(cmake.status().unwrap().success(), "configure LSFG4-VK");
    assert!(
        Command::new("cmake")
            .arg("--build")
            .arg(&build)
            .args(["--config", "Release", "--parallel", "4"])
            .status()
            .unwrap()
            .success(),
        "build LSFG4-VK"
    );
    for path in ["Release", "_deps/ff4-build/Release", "loader"] {
        println!(
            "cargo:rustc-link-search=native={}",
            build.join(path).display()
        );
    }
    for lib in [
        "static=op_bridge",
        "static=lsfg4",
        "vulkan-1",
        "d3d12",
        "dxgi",
    ] {
        println!("cargo:rustc-link-lib={lib}");
    }
}
