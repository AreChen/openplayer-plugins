// SPDX-License-Identifier: GPL-3.0-only
use anyhow::{Context, Result, ensure};
use openplayer_plugin_sdk::native::{self, Call, Provider, op};
use std::{
    ffi::{OsString, c_void},
    fs,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    ptr,
};
use windows_sys::{
    Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW},
    core::w,
};

unsafe extern "C" {
    fn op_adapter(source: u64) -> u64;
    fn op_create(
        device: *mut c_void,
        queue: *mut c_void,
        bytes: *const u8,
        len: usize,
        args: *const u32,
        message: *mut u8,
    ) -> *mut c_void;
    fn op_destroy(p: *mut c_void);
    fn op_step(p: *mut c_void, input: *mut c_void, args: *const u32, message: *mut u8) -> i32;
}

fn steam() -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let mut size = size_of_val(&buf) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Valve\\Steam"),
            w!("SteamPath"),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if status != 0 || size < 4 {
        return None;
    }
    Some(PathBuf::from(OsString::from_wide(
        &buf[..size as usize / 2 - 1],
    )))
}
fn libraries(vdf: &str) -> impl Iterator<Item = PathBuf> + '_ {
    vdf.lines().filter_map(|line| {
        let mut parts = line.split('"');
        parts.next()?;
        if parts.next()? != "path" {
            return None;
        }
        parts.next()?;
        let path = PathBuf::from(parts.next()?.replace("\\\\", "\\"));
        path.is_absolute().then_some(path)
    })
}
fn locate(dir: &Path) -> Option<PathBuf> {
    let local = dir.join("Lossless.dll");
    if local.is_file() {
        return Some(local);
    }
    let root = steam()?;
    let folders = fs::read_to_string(root.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
    std::iter::once(root)
        .chain(libraries(&folders))
        .map(|p| p.join("steamapps/common/Lossless Scaling/Lossless.dll"))
        .find(|p| p.is_file())
}
struct Engine(*mut c_void);
// Each handle is owned by a single serial host session, including teardown.
unsafe impl Send for Engine {}
impl Drop for Engine {
    fn drop(&mut self) {
        unsafe { op_destroy(self.0) }
    }
}
unsafe impl Provider for Engine {
    type Error = anyhow::Error;
    const STAGE: u32 = native::INTERPOLATOR;
    const DELIVERY: i32 = native::TEXTURE_SEQUENCE;
    const FACTORS: u32 = (1 << 2) | (1 << 3) | (1 << 4);
    fn adapter(source: u64) -> Result<u64> {
        let luid = unsafe { op_adapter(source) };
        ensure!(luid != 0, "No available Vulkan 1.2 adapter");
        Ok(luid)
    }
    unsafe fn create(c: &Call) -> Result<Self> {
        ensure!(
            !c.device.is_null()
                && !c.queue.is_null()
                && !c.directory.is_null()
                && (1..=32768).contains(&c.directory_len),
            "Missing native GPU context"
        );
        let root = PathBuf::from(OsString::from_wide(unsafe {
            std::slice::from_raw_parts(c.directory, c.directory_len as usize)
        }));
        let path = locate(&root).context(
            "Install Lossless Scaling on Steam or put Lossless.dll in the plugin runtime folder",
        )?;
        ensure!(
            fs::metadata(&path)?.len() == 6267904,
            "Expected Lossless Scaling Steam build 27515791"
        );
        let bytes = fs::read(path)?;
        let mut msg = [0u8; 384];
        let args = options(c)?;
        let p = unsafe {
            op_create(
                c.device,
                c.queue,
                bytes.as_ptr(),
                bytes.len(),
                args.as_ptr(),
                msg.as_mut_ptr(),
            )
        };
        ensure!(
            !p.is_null(),
            "Cannot initialize LSFG4 for Steam build 27515791. {}",
            String::from_utf8_lossy(&msg).trim_end_matches(char::from(0))
        );
        Ok(Self(p))
    }
    unsafe fn process(&mut self, c: &mut Call) -> Result<()> {
        ensure!(!c.input.is_null(), "Missing input texture");
        let args = match c.op {
            op::INTERPOLATE => options(c)?,
            op::COPY_FRAME => [0, c.value, 0, 0, 0, 0],
            _ => anyhow::bail!("Unknown texture operation"),
        };
        let result = unsafe { op_step(self.0, c.input, args.as_ptr(), c.message.as_mut_ptr()) };
        ensure!(result >= 0, "LSFG4-VK {}", c.diagnostic());
        c.value = result as u32;
        Ok(())
    }
}
openplayer_plugin_sdk::export_video_provider!(Engine);

#[test]
fn detects_secondary_steam_library() {
    let paths = libraries(r#""path" "D:\\Steam Library""#).collect::<Vec<_>>();
    assert_eq!(paths, [PathBuf::from(r"D:\Steam Library")]);
}

fn options(c: &Call) -> Result<[u32; 6]> {
    ensure!(
        (2..=4).contains(&c.value) && c.width > 0 && c.height > 0,
        "Invalid interpolation parameters"
    );
    let (scale, mixed) = match c.settings.count {
        0 => (100, 0),
        2 => (c.settings.values[0], c.settings.values[1]),
        _ => anyhow::bail!("Expected flow scale and precision"),
    };
    ensure!(
        (25..=100).contains(&scale) && mixed <= 1,
        "Invalid optical flow settings"
    );
    Ok([c.width, c.height, c.value, scale, mixed, c.reset])
}

#[test]
fn rejects_invalid_request_before_gpu_dispatch() {
    let mut c = Call::new(op::INTERPOLATE);
    c.width = 1920;
    c.height = 1080;
    for factor in 0..=6 {
        c.value = factor;
        assert_eq!(options(&c).is_ok(), (2..=4).contains(&factor));
    }
    c.value = 3;
    c.settings.count = 2;
    for (flow, precision, valid) in [
        (100, 0, true),
        (25, 1, true),
        (24, 1, false),
        (101, 0, false),
        (75, 2, false),
    ] {
        c.settings.values[..2].copy_from_slice(&[flow, precision]);
        assert_eq!(options(&c).is_ok(), valid);
    }
}
