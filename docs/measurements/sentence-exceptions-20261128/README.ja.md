# 文分割の例外表を抽出する時間とメモリ使用量

日本語 | [English](README.md)

推奨辞書の 4,668,048 表層形から、`export-sentence-exceptions` が出力するのは 18,761 語。
従来は全表層形を複製してバイト順に並べ、そのすべてに対して字幅を畳んでいた。
変更後は trie をたどる途中で文末記号を含む表層形だけを複製し、従来と同じ規則で字幅を畳み、重複を除いて並べる。

| 辞書 | 実時間の中央値（変更前 → 変更後） | 短縮率 | CPU 時間の中央値 | 最大 Working Set の中央値 |
| --- | ---: | ---: | ---: | ---: |
| IPAdic | 365 → 122 ms | 66.7% | 188 → 47 ms | 33.3 → 13.3 MiB |
| IPAdic + NEologd | 3,790 → 829 ms | 78.1% | 2,563 → 625 ms | 468.4 → 134.4 MiB |
| IPAdic + NEologd + SudachiDict（推奨） | 3,572 → 644 ms | 82.0% | 2,813 → 578 ms | 502.0 → 142.8 MiB |

Windows 11（Ryzen 7 5700X）で、Rust 1.98.1 の `cargo build --release --locked` を使用した。
変更前は `4e23f06`、変更後は同じ依存で例外表の抽出を変えた版。入力は v26.11.106 の配布辞書。
親プロセスと子 CLI を論理 CPU 8 に固定し、辞書ごとに各版を 1 回ずつウォームアップした後、先に実行する版を交替して各 5 回測った。
実時間にはプロセス起動とファイル出力を含む。前半は別の検証も動いており、推奨辞書の実時間は変更前 2.151〜4.555 秒、
変更後 0.573〜0.967 秒だった。[全30回の測定値](measurements.jsonl)

各辞書の出力は、ウォームアップを含むすべての実行で変更前後の SHA-256 が一致した。
推奨辞書をリポジトリと同じ相対パスで指定して再生成した例外表は、ヘッダーも含めてリポジトリの 615,056 バイトと一致した
（SHA-256 `0057bdaa5bfa55eb707631352abfbeaa9bb98b604f797b742698eef1e7219cbe`）。

再計測には、変更前後のリリースビルドと同じ版の配布辞書を使う。

```bash
mise exec -- python scripts/bench-dictionary-tooling.py \
  --before path/to/before/hasami --after path/to/after/hasami \
  --dict dict/ipadic.hsd --dict dict/ipadic-neologd.hsd --dict dict/ipadic-neologd-sudachi.hsd \
  --job exceptions --rounds 5 --output measurements.jsonl
```
