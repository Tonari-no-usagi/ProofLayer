# ProofLayer

[English](README.md) | 日本語

ProofLayer は Rust の計算をローカルで証明する Linux 向け CLI の試作版です。現在は RISC Zero zkVM を使い、CPU でフィボナッチ数の計算を証明します。入力と結果はどちらも公開されます。API キーは不要です。

## ビルドと実行

x86-64 Linux に Rust 1.100.1、Cargo、C++ コンパイラ、[rzup](https://dev.risczero.com/api/zkvm/install) を用意し、`rzup install rust 1.97.0` でゲスト用コンパイラを導入します。初回ビルドで依存関係をダウンロードします。リポジトリのルートで実行してください。

```sh
export RISC0_BUILD_LOCKED=1
cargo build --locked
target/debug/proof build
target/debug/proof run 10 output
target/debug/proof verify 10 output
```

Cargo が `guest/src/main.rs` をコンパイルして CLI に組み込みます。`build` サブコマンドは組み込んだプログラムを確認し、識別子を表示します。ゲストを変更したら Cargo で再ビルドしてください。

入力は 0〜46 の整数で、実行ごとに新しい出力先を指定します。この例では `run` と `verify` がともに `{"n":10,"fibonacci":55}` を表示します。エラー時の終了コードは 0 以外です。証明生成時間（ミリ秒）とプロセスの最大常駐メモリ（Linux の VmHWM）は標準エラーに出力します。

## 検証

`proof.bin`、`manifest.json`、`result.json` は内容を一切変更せず、同じディレクトリに保存してください。信頼できる環境でビルドした CLI に、想定する入力を指定して検証します。検証には組み込みのプログラム識別子を使い、両 JSON ファイルを想定したメタデータと証明済みの公開データに照らして確認します。

秘密情報を入力しないでください。外部から受け取ったファイルは、リソース制限を設けた隔離環境で検証してください。この試作版は第三者によるセキュリティ監査を受けていません。

## チェック

結合テストでは実際に証明を生成し、改ざんを検出できるか確認します。

```sh
cargo fmt --check
cargo fmt --manifest-path guest/Cargo.toml --check
RISC0_SKIP_BUILD=1 cargo clippy --locked --all-targets -- -D warnings
cargo test --locked -- --include-ignored
```

## 依存関係の既知のリスク

ホスト側の Cargo Audit で RISC Zero の間接依存に3件の指摘があります。[RSA のタイミングによる情報漏えい](https://rustsec.org/advisories/RUSTSEC-2023-0071.html)、[ruzstd のメモリ枯渇](https://rustsec.org/advisories/RUSTSEC-2026-0344.html)、[tracing-subscriber のログ改ざん](https://rustsec.org/advisories/RUSTSEC-2025-0055.html) です。修正版は現在の依存関係の指定範囲外です。このデモは組み込みゲストを使い、RSA 秘密鍵や外部実行ファイルは受け付けません。ローカルでの試用に限定し、本番利用は避けてください。`cargo audit` と `cargo audit -f guest/Cargo.lock` で再確認できます。
