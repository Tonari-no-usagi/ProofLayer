use std::{
    fs::{self, File},
    io::{Read, Write},
    path::Path,
    time::Instant,
};

use anyhow::{Context, Result, bail, ensure};
use risc0_zkvm::{ExecutorEnv, LocalProver, Prover, Receipt, compute_image_id};
use serde::Serialize;

include!(concat!(env!("OUT_DIR"), "/methods.rs"));

const MAX_PROOF: u64 = 16 * 1024 * 1024;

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
            let result = verify(n, path)?;
            println!("{}", serde_json::to_string(&result)?);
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

fn read_limited(path: &Path, limit: u64) -> Result<Vec<u8>> {
    ensure!(path.symlink_metadata()?.is_file(), "expected regular file");
    let mut bytes = Vec::new();
    File::open(path)?.take(limit + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= limit, "artifact too large");
    Ok(bytes)
}

fn verify(n: u32, path: &Path) -> Result<Output> {
    ensure!(
        read_limited(&path.join("manifest.json"), 4096)? == manifest(n)?,
        "manifest mismatch"
    );
    let bytes = read_limited(&path.join("proof.bin"), MAX_PROOF)?;
    let receipt: Receipt = borsh::from_slice(&bytes)?;
    let result = authenticate(&receipt, n)?;
    ensure!(
        read_limited(&path.join("result.json"), 4096)? == serde_json::to_vec(&result)?,
        "result mismatch"
    );
    Ok(result)
}
