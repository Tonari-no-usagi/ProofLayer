use crate::{FIBONACCI_ID, Output, artifacts};
use anyhow::{Context, Result, bail, ensure};
use risc0_zkvm::Receipt;
use std::{fs, path::Path, process::Command};

const VERIFY_AS: u64 = 512 * 1024 * 1024;
const VERIFY_CPU: u64 = 15;
pub fn authenticate(receipt: &Receipt, expected: u32) -> Result<Output> {
    receipt.verify(FIBONACCI_ID)?;
    let (n, fibonacci): (u32, u32) = receipt.journal.decode()?;
    ensure!(n == expected, "unexpected public input");
    Ok(Output { n, fibonacci })
}

// A length prefix inside a receipt can request more memory than the file size.
// Keep decoder allocation failures and panics out of the calling CLI.
pub fn verify_isolated(n: u32, path: &Path) -> Result<Vec<u8>> {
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
    Ok(output.stdout)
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

pub fn verify_in_worker(n: u32, path: &Path) -> Result<Output> {
    check_worker_limits()?;
    let bundle = artifacts::load(n, path)?;
    let receipt: Receipt = borsh::from_slice(&bundle.proof)?;
    let result = authenticate(&receipt, n)?;
    ensure!(
        bundle.result == serde_json::to_vec(&result)?,
        "result mismatch"
    );
    Ok(result)
}
