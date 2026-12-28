# ProofLayer

English | [日本語](README.ja.md)

ProofLayer aims to give developers a common interface for generating and verifying proofs of computation across different zero-knowledge virtual machines (zkVMs).

## Current status

The `proof` CLI prints the prototype version. It does not yet build or run guest programs, generate proofs, or verify results.

The first milestone is to run a small Rust program on Linux using one zkVM, generate a proof, and verify the result. Verification should reject modified proofs, altered results, and unexpected program identifiers.

## Getting started

Install [Rust and Cargo](https://rustup.rs/) with Rust 1.85 or later for the 2024 edition. From the repository root, run:

```sh
cargo build --locked
cargo run --locked --quiet
```

Expected output:

```text
ProofLayer 0.1.0 (prototype)
```

## Development checks

With the `rustfmt` and `clippy` components installed, run:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```
