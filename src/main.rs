mod artifacts;
mod prover;
mod verifier;

use anyhow::{Context, Result, bail, ensure};
use risc0_zkvm::compute_image_id;
use serde::Serialize;
use std::{io::Write, path::Path};

include!(concat!(env!("OUT_DIR"), "/methods.rs"));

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
                artifacts::check_destination(path)?;
                let proof = prover::prove(n)?;
                eprintln!("proof_ms={} {}", proof.elapsed.as_millis(), proof.peak);
                let result = verifier::authenticate(&proof.receipt, n)?;
                artifacts::save(path, &proof.receipt, &result)?;
            }
            if cmd == "verify" && std::env::var_os("PROOFLAYER_WORKER").is_some() {
                println!(
                    "{}",
                    serde_json::to_string(&verifier::verify_in_worker(n, path)?)?
                );
            } else {
                std::io::stdout().write_all(&verifier::verify_isolated(n, path)?)?;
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
