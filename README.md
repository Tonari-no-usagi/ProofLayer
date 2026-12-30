# ProofLayer

English · [日本語](README.ja.md)

**Generate a proof of a Rust computation on your CPU and verify it in a separate process.** ProofLayer is a Linux CLI prototype built on the [RISC Zero zkVM](https://github.com/risc0/risc0). It runs locally without an API key or a remote prover.

The current demo proves one claim: the [embedded Rust program](guest/src/main.rs) computed the Fibonacci number for a given input. Try it with `10` to verify the result `55`, then see why the same proof fails for `11`.

[Quickstart](#quickstart) · [Verification](#verification) · [Development](#development) · [Security](#known-dependency-risks)

> [!WARNING]
> For local experiments only. **Both the input and result are public.** Never supply secrets. The prototype has not had an independent security review and has [three known dependency risks](#known-dependency-risks).

## Quickstart

### 1. Build the CLI

Use x86-64 Linux with Git, [Rust and Cargo](https://rustup.rs/) (tested with Rust 1.100.1), a C++ compiler and [rzup](https://dev.risczero.com/api/zkvm/install). If you already cloned the repository, start at `rzup install` in the repository root. The first build downloads dependencies.

```sh
git clone https://github.com/Tonari-no-usagi/ProofLayer.git
cd ProofLayer
rzup install rust 1.97.0
export RISC0_BUILD_LOCKED=1
cargo build --locked
target/debug/proof build
```

Cargo compiles the guest program and embeds it in the CLI. The `proof build` command checks the embedded image and prints its ID. Run `cargo build --locked` again after changing the guest.

### 2. Generate and verify a proof

Choose an integer from **0 to 46** and a directory that does not yet exist. Proving can take several minutes in a debug build.

```sh
target/debug/proof run 10 fib-10
target/debug/proof verify 10 fib-10
```

Each command prints the same JSON on success:

```json
{"n":10,"fibonacci":55}
```

`run` also reports proving time in milliseconds and peak process memory (Linux `VmHWM`) on stderr. Use a fresh directory for each new run. You can repeat `verify` on the same files.

### 3. Try a different input

```sh
target/debug/proof verify 11 fib-10
```

This command **should fail** with `manifest mismatch` and a nonzero exit code. The bundle was created for `10`. Verification checks the input you expect independently of the files.

## Verification

To verify on another machine, copy all three files together and use a trusted build of the CLI with the same embedded program. Supply the expected input yourself. The [verifier](src/verifier.rs) checks the receipt against its own program ID and reads the authenticated input and result from the receipt.

| File | What the verifier checks |
| --- | --- |
| `manifest.json` | Engine, version, program ID and expected input |
| `proof.bin` | RISC Zero receipt for the trusted program and its public output |
| `result.json` | Exact JSON bytes reconstructed from the authenticated output |

Keep both JSON files byte-for-byte unchanged. Even reformatting them causes verification to fail. The proof does not establish where the input came from. This version cannot run arbitrary Rust projects or external binaries. Inspect untrusted files only in an isolated environment with resource limits.

### Verification limits

Both `run` and `verify` require Linux procfs and `/usr/bin/prlimit` (util-linux).
Use a regular directory and regular files. The verifier rejects symbolic links
at the bundle directory entry and at each artifact entry.

| Artifact | Maximum size | Processing |
| --- | ---: | --- |
| `manifest.json` | 4 KiB | Compare exact bytes with expected metadata |
| `proof.bin` | 16 MiB | Decode a single Borsh receipt and verify it |
| `result.json` | 4 KiB | Compare exact bytes with the verified result |

The verification process has a shared limit of 512 MiB of virtual address
space and 15 CPU seconds for all three files, including decoding. These
limits do not apply to proof generation or impose a wall-clock timeout.
On verification failure the CLI exits nonzero with a diagnostic on stderr
and no result on stdout. These limits do not replace a sandbox.

## Development

With rustfmt and Clippy installed, run the regular checks:

```sh
export RISC0_BUILD_LOCKED=1
cargo fmt --check
cargo fmt --manifest-path guest/Cargo.toml --check
RISC0_SKIP_BUILD=1 cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

For a real CPU proof and tamper checks, run `cargo test --locked -- --include-ignored` on Linux. This slower test is excluded from routine CI.

[Report an issue](https://github.com/Tonari-no-usagi/ProofLayer/issues/new/choose) · [Feedback and security reporting](CONTRIBUTING.md) · [MVP roadmap](https://github.com/Tonari-no-usagi/ProofLayer/milestone/1)

## Known dependency risks

The host lockfile triggers three Cargo Audit findings through RISC Zero dependencies: [RSA timing leakage](https://rustsec.org/advisories/RUSTSEC-2023-0071.html), [ruzstd memory exhaustion](https://rustsec.org/advisories/RUSTSEC-2026-0344.html), and [tracing-subscriber log manipulation](https://rustsec.org/advisories/RUSTSEC-2025-0055.html). The fixed versions fall outside the current dependency ranges. This demo uses a built-in guest and accepts no RSA private keys or external executables. Keep it local and avoid production use. Recheck with `cargo audit` and `cargo audit -f guest/Cargo.lock`.

### Host exception review

| Dependency path | Temporary restriction | Review trigger |
| --- | --- | --- |
| rzup → rsa 0.9.10 | No RSA private key operations in the demo. | Check for rsa ≥0.10.0 when rzup changes or before adding private key support. |
| object → ruzstd 0.7.3 | Only use the embedded program. Keep resource limits in place. | Check for ruzstd ≥0.9.1 when object changes or before loading external binaries. |
| ark-relations → tracing-subscriber 0.2.25 | Keep untrusted text out of tracing output. | Check for tracing-subscriber ≥0.3.20 when ark-relations changes or before adding logging. |

Recheck all three on RISC Zero updates and before release. Run both audit commands above without exclusions. CI compares host vulnerabilities against the exact advisory, package and version in [audit_host.py](.github/scripts/audit_host.py). New, changed or stale entries fail CI. Review warnings separately. The guest has no exceptions.

When a fix becomes available, confirm the dependency path with `cargo tree -i <crate>`, obtain approval for dependency changes, remove resolved entries from the policy and both READMEs, and rerun both audits and the Linux proof test.

## License

[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

ProofLayer is licensed under the [Apache License, Version 2.0](LICENSE).
See [NOTICE](NOTICE) for attribution. Dependencies retain their own licenses.
Review [third-party terms](THIRD-PARTY.md) before distributing binaries or containers.
