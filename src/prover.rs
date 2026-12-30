use crate::FIBONACCI_ELF;
use anyhow::{Context, Result};
use risc0_zkvm::{ExecutorEnv, LocalProver, Prover, Receipt};
use std::{
    fs,
    time::{Duration, Instant},
};

pub struct Proof {
    pub receipt: Receipt,
    pub elapsed: Duration,
    pub peak: String,
}

pub fn prove(n: u32) -> Result<Proof> {
    let env = ExecutorEnv::builder().write(&n)?.build()?;
    let start = Instant::now();
    let receipt = LocalProver::new("local").prove(env, FIBONACCI_ELF)?.receipt;
    let elapsed = start.elapsed();
    let status = fs::read_to_string("/proc/self/status")?;
    let peak = status
        .lines()
        .find(|s| s.starts_with("VmHWM:"))
        .context("missing peak RSS")?;
    Ok(Proof {
        receipt,
        elapsed,
        peak: peak.to_owned(),
    })
}
