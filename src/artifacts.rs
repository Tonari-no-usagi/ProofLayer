use crate::{FIBONACCI_ELF, Output};
use anyhow::{Result, ensure};
use risc0_zkvm::{Receipt, compute_image_id};
use std::{
    fs::{self, File},
    io::{Read, Write},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::Path,
};

const MAX_PROOF: u64 = 16 * 1024 * 1024;
const MAX_JSON: u64 = 4096;
// Linux x86-64 open(2) flags. Never follow a replaced link or wait on a FIFO.
const O_NOFOLLOW: i32 = 0o400000;
const O_NONBLOCK: i32 = 0o4000;
const O_DIRECTORY: i32 = 0o200000;

pub fn check_destination(path: &Path) -> Result<()> {
    ensure!(!path.try_exists()?, "choose a new output directory");
    Ok(())
}

pub fn save(path: &Path, receipt: &Receipt, result: &Output) -> Result<()> {
    let bytes = borsh::to_vec(receipt)?;
    ensure!(bytes.len() as u64 <= MAX_PROOF, "proof too large");
    fs::create_dir(path)?;
    File::create_new(path.join("proof.bin"))?.write_all(&bytes)?;
    File::create_new(path.join("result.json"))?.write_all(&serde_json::to_vec(result)?)?;
    File::create_new(path.join("manifest.json"))?.write_all(&manifest(result.n)?)?;
    Ok(())
}

fn manifest(n: u32) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec(&serde_json::json!({
        "engine": "risc0-zkvm",
        "version": "3.2.0",
        "image_id": compute_image_id(FIBONACCI_ELF)?.to_string(),
        "n": n,
    }))?)
}

fn read_limited(dir: &File, name: &str, limit: u64) -> Result<Vec<u8>> {
    let file = File::options()
        .read(true)
        .custom_flags(O_NOFOLLOW | O_NONBLOCK)
        .open(format!("/proc/self/fd/{}/{name}", dir.as_raw_fd()))?;
    let meta = file.metadata()?;
    ensure!(meta.is_file() && meta.len() <= limit, "invalid artifact");
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= limit, "artifact too large");
    Ok(bytes)
}

pub struct Bundle {
    pub proof: Vec<u8>,
    pub result: Vec<u8>,
}

pub fn load(n: u32, path: &Path) -> Result<Bundle> {
    let dir = File::options()
        .read(true)
        .custom_flags(O_NOFOLLOW | O_DIRECTORY)
        .open(path)?;
    ensure!(
        read_limited(&dir, "manifest.json", MAX_JSON)? == manifest(n)?,
        "manifest mismatch"
    );
    let json = read_limited(&dir, "result.json", MAX_JSON)?;
    let bytes = read_limited(&dir, "proof.bin", MAX_PROOF)?;
    Ok(Bundle {
        proof: bytes,
        result: json,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artifact_boundary_and_links() -> Result<()> {
        let path = std::env::temp_dir().join(format!("prooflayer-files-{}", std::process::id()));
        fs::create_dir(&path)?;
        let dir = File::open(&path)?;
        let file = path.join("artifact");
        fs::write(&file, b"1234")?;
        assert_eq!(read_limited(&dir, "artifact", 4)?, b"1234");
        assert!(read_limited(&dir, "artifact", 3).is_err());
        std::os::unix::fs::symlink(&file, path.join("link"))?;
        assert!(read_limited(&dir, "link", 4).is_err());
        fs::remove_file(path.join("link"))?;
        fs::remove_file(file)?;
        fs::remove_dir(path)?;
        Ok(())
    }
}
