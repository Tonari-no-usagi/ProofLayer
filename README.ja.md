# ProofLayer

[English](README.md) | 日本語

ProofLayer は、開発者がさまざまなゼロ知識仮想マシン（zkVM）で計算の正しさを証明・検証できるように、共通のインターフェースを提供することを目指しています。

## 開発状況

現在の CLI `proof` は試作版のバージョンを表示します。ゲストプログラムのビルドと実行、証明の生成、結果の検証は未実装です。

最初の目標は、Linux 上で単一の zkVM を使って小さな Rust プログラムを実行し、証明を生成して結果を検証することです。検証時には、証明や結果の改変、プログラム識別子の不一致を検出して拒否できるようにします。

## はじめに

Rust 2024 エディションに対応する [Rust と Cargo](https://rustup.rs/)（Rust 1.85 以降）をインストールし、リポジトリのルートで次のコマンドを実行します。

```sh
cargo build --locked
cargo run --locked --quiet
```

次のように表示されます。

```text
ProofLayer 0.1.0 (prototype)
```

## 開発時のチェック

`rustfmt` と `clippy` コンポーネントをインストールした状態で、次のコマンドを実行します。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```
