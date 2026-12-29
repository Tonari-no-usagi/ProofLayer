use std::{
    fs::{self, File},
    io::{Read, Write},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::Path,
    process::Command,
    time::Instant,
};

use anyhow::{Context, Result, bail, ensure};
use risc0_zkvm::{ExecutorEnv, LocalProver, Prover, Receipt, compute_image_id};
use serde::Serialize;

include!(concat!(env!("OUT_DIR"), "/methods.rs"));

const MAX_PROOF: u64 = 16 * 1024 * 1024;
const MAX_JSON: u64 = 4096;
const VERIFY_AS: u64 = 512 * 1024 * 1024;
const VERIFY_CPU: u64 = 15;
// Linux x86-64 open(2) flags. Never follow a replaced link or wait on a FIFO.
const O_NOFOLLOW: i32 = 0o400000;
const O_NONBLOCK: i32 = 0o4000;
const O_DIRECTORY: i32 = 0o200000;

fn main() -> Result<()> {
    ensure!(
        std::env::var_os("RISC0_DEV_MODE").is_none(),
        "unset RISC0_DEV_MODE"
    );
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd] if cmd == "build" => {
            let id = compute_image_id(FIBONACCI_ELF)?;
            ensure!(id.as_words() == FIBONACCI_ID, "guest image mismatch");
            println!("{id}");
        }
        [cmd, input, dir] if cmd == "run" || cmd == "verify" => {
            let n: u32 = input.parse().context("expected an integer from 0 to 46")?;
            ensure!(n <= 46, "input exceeds 46");
            let path = Path::new(dir);
            if cmd == "run" {
                prove(n, path)?;
            }
            if cmd == "verify" && std::env::var_os("PROOFLAYER_WORKER").is_some() {
                check_worker_limits()?;
                println!("{}", serde_json::to_string(&verify(n, path)?)?);
            } else {
                verify_isolated(n, path)?;
            }
        }
        _ => bail!("usage: proof build | proof run N DIR | proof verify N DIR"),
    }
    Ok(())
}

#[derive(Serialize)]
struct Output {
    n: u32,
    fibonacci: u32,
}

fn authenticate(receipt: &Receipt, expected: u32) -> Result<Output> {
    receipt.verify(FIBONACCI_ID)?;
    let (n, fibonacci): (u32, u32) = receipt.journal.decode()?;
    ensure!(n == expected, "unexpected public input");
    Ok(Output { n, fibonacci })
}

fn prove(n: u32, path: &Path) -> Result<()> {
    ensure!(!path.try_exists()?, "choose a new output directory");
    let env = ExecutorEnv::builder().write(&n)?.build()?;
    let start = Instant::now();
    let receipt = LocalProver::new("local").prove(env, FIBONACCI_ELF)?.receipt;
    let elapsed = start.elapsed();
    let status = fs::read_to_string("/proc/self/status")?;
    let peak = status
        .lines()
        .find(|s| s.starts_with("VmHWM:"))
        .context("missing peak RSS")?;
    eprintln!("proof_ms={} {peak}", elapsed.as_millis());
    let result = authenticate(&receipt, n)?;
    let bytes = borsh::to_vec(&receipt)?;
    ensure!(bytes.len() as u64 <= MAX_PROOF, "proof too large");
    fs::create_dir(path)?;
    File::create_new(path.join("proof.bin"))?.write_all(&bytes)?;
    File::create_new(path.join("result.json"))?.write_all(&serde_json::to_vec(&result)?)?;
    File::create_new(path.join("manifest.json"))?.write_all(&manifest(n)?)?;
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

// A length prefix inside a receipt can request more memory than the file size.
// Keep decoder allocation failures and panics out of the calling CLI.
fn verify_isolated(n: u32, path: &Path) -> Result<()> {
    let output = Command::new("/usr/bin/prlimit")
        .arg(format!("--as={VERIFY_AS}"))
        .arg(format!("--cpu={VERIFY_CPU}"))
        .args(["--core=0", "--"])
        .arg(std::env::current_exe()?)
        .arg("verify")
        .arg(n.to_string())
        .arg(path)
        .env_clear()
        .env("PROOFLAYER_WORKER", "1")
        .env("RAYON_NUM_THREADS", "1")
        .output()
        .context("cannot start verifier with /usr/bin/prlimit")?;
    if !output.status.success() {
        match output.stderr.as_slice() {
            b"Error: manifest mismatch\n" => bail!("manifest mismatch"),
            b"Error: result mismatch\n" => bail!("result mismatch"),
            _ => bail!("invalid proof bundle or verification resource limit exceeded"),
        }
    }
    std::io::stdout().write_all(&output.stdout)?;
    Ok(())
}

fn check_worker_limits() -> Result<()> {
    let limits = fs::read_to_string("/proc/self/limits")?;
    for (name, max) in [
        ("Max address space", VERIFY_AS),
        ("Max cpu time", VERIFY_CPU),
        ("Max core file size", 0),
    ] {
        let hard = limits
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .and_then(|values| values.split_whitespace().nth(1))
            .and_then(|s| s.parse::<u64>().ok());
        ensure!(
            hard.is_some_and(|limit| limit <= max),
            "missing verifier limits"
        );
    }
    Ok(())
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

fn verify(n: u32, path: &Path) -> Result<Output> {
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
    let receipt: Receipt = borsh::from_slice(&bytes)?;
    let result = authenticate(&receipt, n)?;
    ensure!(json == serde_json::to_vec(&result)?, "result mismatch");
    Ok(result)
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
