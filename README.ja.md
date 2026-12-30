# ProofLayer

[English](README.md) · 日本語

**Rust で計算した結果の証明を手元の CPU で生成し、別のプロセスで検証できます。** ProofLayer は [RISC Zero zkVM](https://github.com/risc0/risc0) を使った Linux 向け CLI の試作版です。API キーや外部の証明サービスは不要です。

現在のデモでは、[組み込みの Rust プログラム](guest/src/main.rs) が指定した入力に対してフィボナッチ数を計算したことを証明します。入力 `10` に対する結果 `55` を検証し、同じ証明を入力 `11` に使うと失敗することを試せます。

[クイックスタート](#クイックスタート) · [検証の仕組み](#検証の仕組み) · [開発](#開発) · [セキュリティ](#依存関係の既知のリスク)

> [!WARNING]
> ローカルでの実験用です。**入力と結果はどちらも公開されます。** 秘密情報を入力しないでください。第三者によるセキュリティ監査は未実施で、[依存関係に既知のリスクが3件](#依存関係の既知のリスク)あります。

## クイックスタート

### 1. CLI をビルドする

x86-64 Linux に Git、[Rust と Cargo](https://rustup.rs/)（Rust 1.100.1 で動作確認）、C++ コンパイラ、[rzup](https://dev.risczero.com/api/zkvm/install) を用意します。クローン済みの場合はリポジトリのルートで `rzup install` から実行してください。初回ビルドでは依存関係をダウンロードします。

```sh
git clone https://github.com/Tonari-no-usagi/ProofLayer.git
cd ProofLayer
rzup install rust 1.97.0
export RISC0_BUILD_LOCKED=1
cargo build --locked
target/debug/proof build
```

Cargo が証明対象のプログラム（ゲスト）をコンパイルし、CLI に組み込みます。`proof build` は組み込んだプログラムを確認し、識別子を表示します。ゲストを変更したら `cargo build --locked` を再実行してください。

### 2. 証明を生成して検証する

入力には **0〜46 の整数**、出力先にはまだ存在しないディレクトリを指定します。デバッグビルドでは証明生成に数分かかることがあります。

```sh
target/debug/proof run 10 fib-10
target/debug/proof verify 10 fib-10
```

成功すると、両コマンドがそれぞれ次の JSON を出力します。

```json
{"n":10,"fibonacci":55}
```

`run` は証明生成時間（ミリ秒）とプロセスの最大常駐メモリ（Linux の `VmHWM`）も標準エラーに出力します。証明を生成するたびに新しい出力先を指定してください。`verify` は同じファイルに対して何度でも実行できます。

### 3. 入力を変えて試す

```sh
target/debug/proof verify 11 fib-10
```

ここでは `manifest mismatch` と表示され、終了コードが 0 以外になれば**期待どおりの動作です**。この証明は入力 `10` に対するものです。検証時にはファイルの内容と、検証者が指定した入力が一致するかを確認します。

## 検証の仕組み

別のマシンで検証する場合は、次の3ファイルをまとめてコピーします。同じプログラムを組み込んだ信頼できる CLI を使い、想定する入力は検証者自身が指定します。[検証処理](src/verifier.rs) は CLI に組み込まれたプログラム識別子を使って証明を検証し、認証された入力と結果を読み取ります。

| ファイル | 検証する内容 |
| --- | --- |
| `manifest.json` | エンジン、バージョン、プログラム識別子、想定した入力 |
| `proof.bin` | 信頼するプログラムとその公開出力に対する RISC Zero の証明（レシート） |
| `result.json` | 認証済みの出力から再構成した JSON とバイト単位で一致するか |

両方の JSON ファイルは整形するだけでも検証に失敗します。証明は入力の出所までは保証しません。現在は任意の Rust プロジェクトや外部バイナリの実行には対応していません。外部から受け取ったファイルはリソース制限を設けた隔離環境で検証してください。

### 検証時の制限

`run` と `verify` には Linux の procfs と `/usr/bin/prlimit`（util-linux）が必要です。
通常のディレクトリと通常ファイルを使用してください。検証対象ディレクトリ自体や
各ファイルがシンボリックリンクの場合は拒否します。

| ファイル | サイズ上限 | 処理 |
| --- | ---: | --- |
| `manifest.json` | 4 KiB | 想定したメタデータとバイト単位で比較 |
| `proof.bin` | 16 MiB | Borsh 形式のレシートを1件デコードして検証 |
| `result.json` | 4 KiB | 検証済みの結果とバイト単位で比較 |

デコードを含む3ファイルの検証全体で、仮想アドレス空間を 512 MiB、CPU 時間を15秒に制限します。
証明生成には適用されません。実際の経過時間には上限を設けていません。
検証失敗時は標準エラーに診断を出し、標準出力に結果を出さず、0 以外の終了コードを返します。
この制限だけでは隔離環境の代わりにはなりません。

## 開発

rustfmt と Clippy をインストールし、通常のチェックを実行します。

```sh
export RISC0_BUILD_LOCKED=1
cargo fmt --check
cargo fmt --manifest-path guest/Cargo.toml --check
RISC0_SKIP_BUILD=1 cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

実際に CPU で証明を生成して改ざん検出まで確認するには、Linux で `cargo test --locked -- --include-ignored` を実行します。時間がかかるため、通常の CI ではこのテストを省いています。

[Issue を作成](https://github.com/Tonari-no-usagi/ProofLayer/issues/new/choose) · [フィードバックと脆弱性の報告方法](CONTRIBUTING.md) · [MVP の開発計画](https://github.com/Tonari-no-usagi/ProofLayer/milestone/1)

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

## ライセンス

[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

ProofLayer は [Apache License 2.0](LICENSE) の下で提供されます。
著作権表示は [NOTICE](NOTICE) を参照してください。依存ライブラリにはそれぞれのライセンスが適用されます。
バイナリやコンテナの配布前に[第三者ライセンスと配布条件](THIRD-PARTY.md)を確認してください。
