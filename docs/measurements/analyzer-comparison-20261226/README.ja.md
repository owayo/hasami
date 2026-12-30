# 形態素解析器の比較（2026-12-26）

日本語 | [English](README.md)

[API と起動時間の比較](../../benchmark.ja.md#2026-12-26-の-api-と起動時間の比較)の測定記録。表の時間は中央値、1 周は『坊っちゃん』の全 482 行。前回の [Windows での記録](../../benchmark.ja.md#2026-10-27-の-api-比較)とは機種も版も異なる。

## 条件

Apple M2（8 コア）、メモリ 24 GiB、macOS 27.3.1 arm64。Rust 1.99.0、Python 3.14.8、Temurin 27+35、hyperfine 2.0.0。解析を呼ぶスレッドは 1 本で CPU は固定していない。事前の出力検査でファイルを読み、OS のページキャッシュを残して測定した。キャッシュが冷えた状態は未測定。

**計測中にほかの処理の負荷が変動した。** 同じ設定でも全行の時間が大きく延びた回がある。遅い回を含めてすべて集計した。中央値の小さな差から実装の速さを順位付けする用途には向かない。

| 設定 | 実装 | 辞書 |
| --- | --- | --- |
| hasami / hasami-python | [計測時の main 975bbe2](https://github.com/owayo/hasami/commit/975bbe208a14fd76ff1ec1ae0ed4e7ea97d11647) から Rust と公式 PyO3 拡張をビルド | [v26.12.104 の配布辞書](https://github.com/owayo/hasami/releases/tag/v26.12.104)（HSD v6）。ipadic、neologd、merged はそれぞれ ipadic、ipadic-neologd、ipadic-neologd-sudachi |
| mecab / mecab-python | [MeCab](https://taku910.github.io/mecab/) 0.996 C API、[mecab-python3](https://pypi.org/project/mecab-python3/1.0.12/) 1.0.12 | IPAdic 2.7.0-20070801（UTF-8） |
| sudachi-java-A | [Sudachi](https://github.com/WorksApplications/Sudachi) 0.8.2、`-Xms256m -Xmx1g` | [SudachiDict core 20261015](https://pypi.org/project/SudachiDict-core/20261015/) V1、A モード |
| sudachi-rs-A / sudachi-python-A | [sudachi.rs](https://github.com/WorksApplications/sudachi.rs) 0.7.0、[SudachiPy](https://pypi.org/project/SudachiPy/0.7.0/) 0.7.0 | Java と同一のファイルと分割モード |

hasami 本体の版は 26.12.104。今回の保守変更を取り込む前のコードを測った。hasami の ipadic には[独自の修復・追加](../../../README.md#辞書)があり、MeCab の IPAdic と内容が異なる。測定結果には語彙・分割単位・返す情報の違いが反映される。

## 入力と検査

青空文庫の夏目漱石『[坊っちゃん](https://www.aozora.gr.jp/cards/000148/card752.html)』の本文を Shift_JIS から UTF-8 に変換した。ルビと注記を除き、章見出しと日付を残し、空でない段落を 1 行ずつ記録した。265,281 バイトで、[原本の URL・利用条件・変換記録](../analyzer-comparison-20261004-main/corpus-manifest.json)は前回と同じ。入力と辞書の SHA-256 は [manifest.json](manifest.json) に記録した。

各行の改行を除き、行ごとに解析した。位置は行頭を 0 とする UTF-8 バイト単位で、終端は含まない。空文字列と空白だけのトークンを集計から外し、表層と原文の一致、範囲の重複、非空白部分の欠落を検査した。各周の検査値は各トークンの表層、区切りの 0xff、開始と終端（各 8 バイト、リトルエンディアン）の順に FNV-1a 64 で計算した。

各ネイティブ実装と Python 版で辞書を共有した 5 組について、全行の表層・開始・終端・品詞・読み・原形が一致した。SudachiPy の照合相手は sudachi.rs。検査結果は manifest の `binding_output_comparisons` にある。

## 時間とメモリの測り方

- 各構成を新しいプロセスで 6 ラウンド実行した。実行順の先頭を毎回ずらし、1 回おきに反転した。ロードはランタイムの起動と import が済んでから辞書と解析器の準備まで。初回まではロード開始から先頭 1 行の結果を消費するまで。どちらも 6 標本で、mmap 全ページの読み込みは要求しない。
- 初回の後、全行を 5 周してから 10 周を測定した。全行の時間は各構成 60 標本で、IQR は第 3 四分位数と第 1 四分位数の差。解析、表層と位置の取得、検査値の計算を含む。入力ファイルの読み込みと JSON 出力は含まない。Python はオブジェクト生成、属性取得、UTF-8 変換と検査ループも含む。Java の JIT と GC は動作したままで、反復中の変動も含む。
- RSS は API を測るプロセス全体の最大常駐メモリで、各ラウンド 1 標本。ランタイムや辞書の参照済みページを含む。
- 起動込みの欄は共通の測定プログラムを [hyperfine](https://github.com/sharkdp/hyperfine) の `--shell=none --warmup 2 --runs 10` で実行した。プロセス起動、入力、ロード、先頭 1 行の初回解析、全行 1 周、測定用 JSON の出力と終了までを含む。各製品の標準 CLI は測っていない。CPU 時間は同区間のプロセス全体の値で、補助スレッドが並列に動く場合は経過時間を超える。

## 分割と素性の回帰確認

[6 文の期待値](../analyzer-comparison-20261004-main/regression-fixture.jsonl)を使った結果は [accuracy.json](accuracy.json) にある。境界は行末以外の終了位置、区間は開始と終了の組で評価した。品詞を共通の大分類にそろえ、区間と各項目の両方が一致した数を、その項目の注釈数で割った。欠落も分母に含める。読みと原形は句点を除いた 19 語だけに注釈がある。人による注釈レビューは未実施で、『坊っちゃん』には正解を付けていない。一般の文章に対する精度は評価していない。

## 保存値からの再集計

リポジトリのルートで次を実行する。Python 標準ライブラリだけを使い、測定プログラムや辞書の取得は不要。[API の全反復](api.jsonl) と [hyperfine の測定値](cli.json) から、反復の重複・欠落、行数、バイト数、トークン数、検査値、プロセスの終了コードと時間の単位を確認して表を出力する。

```bash
mise exec -- python docs/measurements/analyzer-comparison-20261226/summary.py
```

| 設定 | ロード ms | 初回まで ms | 全行 ms | IQR ms | RSS MiB | 起動込み ms | 同 CPU ms | トークン数 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| hasami-ipadic | 0.259 | 0.306 | 20.866 | 8.427 | 19.1 | 28.920 | 27.241 | 57,108 |
| hasami-neologd | 0.248 | 0.302 | 24.383 | 14.477 | 81.0 | 33.452 | 31.914 | 56,290 |
| hasami-merged | 0.276 | 0.331 | 26.131 | 10.012 | 89.5 | 38.577 | 37.011 | 55,867 |
| hasami-python-ipadic | 0.297 | 0.361 | 291.193 | 115.275 | 39.9 | 259.616 | 250.447 | 57,108 |
| hasami-python-neologd | 0.302 | 0.385 | 273.559 | 140.664 | 101.8 | 264.685 | 256.121 | 56,290 |
| hasami-python-merged | 0.280 | 0.345 | 246.944 | 65.956 | 110.1 | 380.744 | 366.358 | 55,867 |
| mecab-ipadic | 0.953 | 0.967 | 14.806 | 23.448 | 24.4 | 38.651 | 34.945 | 57,070 |
| mecab-python-ipadic | 1.705 | 1.764 | 292.796 | 326.834 | 45.9 | 357.814 | 344.847 | 57,070 |
| sudachi-java-A | 162.339 | 178.259 | 256.837 | 213.694 | 336.5 | 832.383 | 2384.549 | 58,037 |
| sudachi-rs-A | 35.850 | 35.903 | 64.874 | 19.251 | 146.4 | 97.982 | 95.560 | 58,037 |
| sudachi-python-A | 32.287 | 32.431 | 305.767 | 138.123 | 168.7 | 467.323 | 447.690 | 58,037 |
