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

### ホスト側の例外の見直し

| 依存経路 | 暫定措置 | 再確認の条件 |
| --- | --- | --- |
| rzup → rsa 0.9.10 | デモで RSA 秘密鍵を扱わない。 | rzup の変更時または秘密鍵対応前に rsa 0.10.0 以上を利用できるか確認する。 |
| object → ruzstd 0.7.3 | 組み込みプログラムだけを使い、リソースを制限する。 | object の変更時または外部バイナリの読み込み対応前に ruzstd 0.9.1 以上を利用できるか確認する。 |
| ark-relations → tracing-subscriber 0.2.25 | 信頼できない文字列をトレースログに出力しない。 | ark-relations の変更時またはログ機能の追加前に tracing-subscriber 0.3.20 以上を利用できるか確認する。 |

RISC Zero の更新時とリリース前に、上記の監査コマンドを両方とも除外なしで実行します。CI はホスト側の脆弱性を [audit_host.py](.github/scripts/audit_host.py) の勧告 ID・パッケージ名・バージョンと照合し、追加・変更・解消のいずれでも失敗します。警告は別途確認します。ゲスト側に例外はありません。

修正版が利用可能になったら `cargo tree -i <crate>` で依存経路を確認し、依存関係の変更について承認を得ます。解消済みの項目を判定スクリプトと日英両方の README から削除し、両方の監査と Linux の実証明テストを再実行します。
