mod catalog;

use std::{env, ffi::OsStr, fs, io, path::Path, process::ExitCode};

const USAGE: &str =
    "Usage: openplayer-official-plugins [--check] OUTPUT_DIRECTORY SUBTITLE_GUEST.wasm";

fn write_or_check(path: &Path, bytes: &[u8], check: bool) -> Result<(), String> {
    match fs::read(path) {
        Ok(prior) if prior == bytes => return Ok(()),
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("{}: {e}", path.display())),
    }
    if check {
        return Err(format!(
            "Missing or outdated package file: {}",
            path.display()
        ));
    }
    fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1).peekable();
    let check = args.next_if(|arg| arg == OsStr::new("--check")).is_some();
    let output = args.next().ok_or(USAGE)?;
    let guest_path = args.next().ok_or(USAGE)?;
    if args.next().is_some() {
        return Err(USAGE.into());
    }

    let output = Path::new(&output);
    let guest_path = Path::new(&guest_path);
    let guest = fs::read(guest_path).map_err(|e| format!("{}: {e}", guest_path.display()))?;
    if !guest.starts_with(b"\0asm\x01\0\0\0") {
        return Err(format!(
            "Expected a WebAssembly module: {}",
            guest_path.display()
        ));
    }
    if !check {
        fs::create_dir_all(output).map_err(|e| format!("{}: {e}", output.display()))?;
    }
    for (file, manifest) in catalog::MANIFESTS {
        let manifest = manifest.replace("\r\n", "\n");
        write_or_check(&output.join(file), manifest.as_bytes(), check)?;
    }
    write_or_check(&output.join("subtitle-typography.wasm"), &guest, check)
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
