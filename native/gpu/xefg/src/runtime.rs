use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::Read,
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};
use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;

const CUDA_RUNTIME: [(&str, u64, &str); 2] = [
    (
        "libxess_fg.dll",
        6_684_160,
        "2ae29529f926036708e5908dc5a902f4db05578ae860c4958e39600659a8e415",
    ),
    (
        "libxell.dll",
        415_368,
        "d2030dcd694fda8f2ec7e044b13e6db8f0b56d4ba9113a5efad334e3f3ded8c7",
    ),
];

pub struct VerifiedXeFg {
    pub(super) directory: PathBuf,
    // Retain a read-only lease on both verified files through DLL load and playback.
    _libraries: [File; 2],
}

impl VerifiedXeFg {
    pub fn open(directory: &Path) -> Result<Self> {
        let directory = directory
            .canonicalize()
            .context("CUDA XeMFG runtime folder is missing")?;
        let [fg, latency] = CUDA_RUNTIME;
        let libraries = [
            verify_library(&directory, fg)?,
            verify_library(&directory, latency)?,
        ];
        Ok(Self {
            directory,
            _libraries: libraries,
        })
    }
}

pub(super) fn verify_library(
    directory: &Path,
    (name, bytes, sha256): (&str, u64, &str),
) -> Result<File> {
    let path = directory.join(name);
    ensure!(
        path.canonicalize().as_deref().ok() == Some(path.as_path()),
        "{name} is missing or is a link"
    );
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&path)
        .with_context(|| format!("Open {name}"))?;
    ensure!(
        file.metadata()?.len() == bytes,
        "{name} has an unexpected size"
    );
    let mut digest = Sha256::new();
    let mut buffer = [0; 16 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .with_context(|| format!("Read {name}"))?;
        if read == 0 {
            break;
        }
        digest.update(&buffer[..read]);
    }
    ensure!(
        hex::encode(digest.finalize()) == sha256,
        "{name} does not match the supported runtime"
    );
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_verification_rejects_an_equal_length_replacement() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let directory = temp.path().canonicalize()?;
        let path = directory.join("sample.dll");
        std::fs::write(&path, b"trusted")?;
        let digest = hex::encode(Sha256::digest(b"trusted"));
        let lease = verify_library(&directory, ("sample.dll", 7, &digest))?;
        assert!(std::fs::write(&path, b"changed").is_err());
        drop(lease);
        std::fs::write(&path, b"changed")?;
        assert!(verify_library(&directory, ("sample.dll", 7, &digest)).is_err());
        Ok(())
    }
}
