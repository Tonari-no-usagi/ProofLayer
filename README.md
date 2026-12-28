# ProofLayer

English | [日本語](README.ja.md)

ProofLayer is a Linux CLI prototype for proving Rust computations locally. It uses the RISC Zero zkVM to prove a single Fibonacci program on the CPU. Both the input and result are public. No API key is required.

## Build and run

Use x86-64 Linux with Rust 1.100.1, Cargo, a C++ compiler, and [rzup](https://dev.risczero.com/api/zkvm/install). Install the guest compiler with `rzup install rust 1.97.0`. The first build downloads dependencies. From the repository root:

```sh
export RISC0_BUILD_LOCKED=1
cargo build --locked
target/debug/proof build
target/debug/proof run 10 output
target/debug/proof verify 10 output
```

Cargo compiles and embeds `guest/src/main.rs`. The `build` subcommand checks the embedded image and prints its ID. Rebuild with Cargo after changing the guest.

Use an integer from 0 to 46 and a new directory for each run. Both `run` and `verify` print `{"n":10,"fibonacci":55}` for this example. Errors return a nonzero exit code. The prover reports elapsed milliseconds and process peak resident memory (Linux VmHWM) on stderr.

## Verification

Keep `proof.bin`, `manifest.json`, and `result.json` together and byte-for-byte unchanged. Verify with a trusted build of the CLI and the input you expect. The verifier uses the embedded program ID and checks both JSON files against the expected metadata and authenticated public data.

Do not use secret inputs. Run this prototype in an isolated environment with resource limits when inspecting untrusted files. It has not undergone an independent security review.

## Checks

The integration test generates a real proof and checks tampering.

```sh
cargo fmt --check
cargo fmt --manifest-path guest/Cargo.toml --check
RISC0_SKIP_BUILD=1 cargo clippy --locked --all-targets -- -D warnings
cargo test --locked -- --include-ignored
```

## Known dependency risks

The host lockfile triggers three Cargo Audit findings through RISC Zero dependencies: [RSA timing leakage](https://rustsec.org/advisories/RUSTSEC-2023-0071.html), [ruzstd memory exhaustion](https://rustsec.org/advisories/RUSTSEC-2026-0344.html), and [tracing-subscriber log manipulation](https://rustsec.org/advisories/RUSTSEC-2025-0055.html). The fixed versions fall outside the current dependency ranges. This demo uses a built-in guest and accepts no RSA private keys or external executables. Keep it local and avoid production use. Recheck with `cargo audit` and `cargo audit -f guest/Cargo.lock`.
