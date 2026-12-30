# ベンチマーク

日本語 | [English](benchmark.md)

## 2026-12-26 の API と起動時間の比較

2026-12-26 に Apple M2（24 GiB、macOS 27.3.1）で夏目漱石『坊っちゃん』の 482 行（265,281 バイト）を解析しました。推奨辞書 `ipadic-neologd-sudachi` での全行解析は Rust で **26.131 ms**、Python で **246.944 ms** でした。

hasami は [計測時の main 975bbe2](https://github.com/owayo/hasami/commit/975bbe208a14fd76ff1ec1ae0ed4e7ea97d11647) と配布辞書 v26.12.104、MeCab は 0.996 と IPAdic 2.7.0、Sudachi は Java 0.8.2 と Rust 0.7.0 で同じ SudachiDict core 20261015（A モード）を使いました。辞書の語彙や分割単位は実装によって異なります。

時間と最大 RSS は中央値です。解析は 1 スレッドで、事前検査で温まった OS のキャッシュを使いました。初回までの時間にはロードと先頭 1 行の解析を含みます。全行はウォームアップ後の 1 周、最大 RSS はプロセス全体の値です。起動込みの欄は、共通の測定プログラムを起動し、初回解析と全行 1 周を終えて終了するまでの時間です。

**測定中にマシンの負荷が変動しました。** 全行の IQR は 60 回のうち中央 50% が収まる時間の幅です。起動込みの測定は別の時間帯に行ったため、全行の中央値を下回る構成もあります。

### ネイティブ API

| 実装 / 辞書 | ロード ms | 初回まで ms | 全行 ms | 全行の IQR ms | 最大 RSS MiB | 起動込み ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| hasami / ipadic | 0.259 | 0.306 | 20.866 | 8.427 | 19.1 | 28.920 |
| hasami / ipadic-neologd | 0.248 | 0.302 | 24.383 | 14.477 | 81.0 | 33.452 |
| hasami / 推奨辞書 | 0.276 | 0.331 | 26.131 | 10.012 | 89.5 | 38.577 |
| MeCab / IPAdic | 0.953 | 0.967 | 14.806 | 23.448 | 24.4 | 38.651 |
| Sudachi Java / core A | 162.339 | 178.259 | 256.837 | 213.694 | 336.5 | 832.383 |
| sudachi.rs / core A | 35.850 | 35.903 | 64.874 | 19.251 | 146.4 | 97.982 |

### Python API

Python 3.14.8、hasami の公式 PyO3 拡張、mecab-python3 1.0.12、SudachiPy 0.7.0 を使いました。全行の時間にはトークンの生成・属性の取得と Python での検査値の計算が含まれます。

| 実装 / 辞書 | ロード ms | 初回まで ms | 全行 ms | 全行の IQR ms | 最大 RSS MiB | 起動込み ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| hasami / ipadic | 0.297 | 0.361 | 291.193 | 115.275 | 39.9 | 259.616 |
| hasami / ipadic-neologd | 0.302 | 0.385 | 273.559 | 140.664 | 101.8 | 264.685 |
| hasami / 推奨辞書 | 0.280 | 0.345 | 246.944 | 65.956 | 110.1 | 380.744 |
| mecab-python3 / IPAdic | 1.705 | 1.764 | 292.796 | 326.834 | 45.9 | 357.814 |
| SudachiPy / core A | 32.287 | 32.431 | 305.767 | 138.123 | 168.7 | 467.323 |

### 分割と読みの回帰確認

速度測定とは別の 6 文を使いました。人による注釈レビューを経ていない小さなテストのため、一般の文章に対する精度は未評価です。

| 実装 | 区間 F1 | 品詞 | 読み | 原形 |
| --- | ---: | ---: | ---: | ---: |
| hasami（3 辞書）・MeCab、各 Python 版 | 1.00 | 25/25 | 19/19 | 19/19 |
| Sudachi Java・sudachi.rs・SudachiPy | 1.00 | 25/25 | 17/19 | 19/19 |

読みの 2 件の差は「私」（期待値はワタシ、Sudachi はワタクシ）と「明日」（アシタ、アス）で、いずれも複数の読みがある語です。

[測定条件・全標本・再集計手順](measurements/analyzer-comparison-20261226/README.ja.md)を公開しています。以下の Windows での測定は機種や辞書の版が異なるため、版ごとの速度差を求める用途には使えません。

### 測定に使った辞書

配布辞書はリリースに添付しています。下表は 2026-12-26 のベンチマークに使った [v26.12.104](https://github.com/owayo/hasami/releases/tag/v26.12.104) の非圧縮 `.hsd` の大きさです（1 MB は 1,000,000 バイト）。

| 辞書 | 内容 | 大きさ | 推奨用途 |
|------|------|------:|---------|
| `ipadic` | IPAdic（独自補正・追加済み） | 15.7 MB | 軽量・基本用途 |
| `ipadic-neologd` | IPAdic（独自補正・追加済み）+ NEologd | 196.6 MB | 新語・固有名詞対応 |
| `ipadic-neologd-sudachi` | IPAdic（独自補正・追加済み）+ NEologd + SudachiDict | 210.8 MB | **推奨**（最大語彙） |

## 2026-10-27 の API 比較

2026-10-27、正式版 **26.10.107** を測定しました。AMD Ryzen 7 5700X（8 コア・16 論理 CPU）・RAM 32 GiB、Windows 11 10.0.26300 x64。
入力は青空文庫の夏目漱石『坊っちゃん』482 行・265,281 B。Rust 1.99.1、Python 3.14.10、Temurin Java 27+35、uv 0.13.5、Gradle 9.8.2、hyperfine 2.0.0 を使いました。
Python 3.15 では mecab-python3 1.0.12 をビルドできなかったため、全 Python 構成を 3.14 系の最新版 3.14.10 にそろえています。

| 実装 | 版 | 辞書 |
| --- | --- | --- |
| hasami Rust / 公式 PyO3 | 26.10.107、同じ [commit 2ef769e](https://github.com/owayo/hasami/commit/2ef769ea807669652e2b36fc7189bc104f74789a) | [v26.10.107 の配布辞書](https://github.com/owayo/hasami/releases/tag/v26.10.107) 3 種、形式 v5、公開サイズ・SHA-256 と全件検証を確認 |
| MeCab C / mecab-python3 | 0.996 / 1.0.12、同じ同梱 DLL | IPAdic 2.7.0-20070801（ipadic 1.0.0 のコンパイル済み UTF-8 辞書） |
| Sudachi Java | 0.8.2 | SudachiDict 20260723.1 core / V1、A モード |
| sudachi.rs / SudachiPy | 0.7.0 | Java 版と同じ辞書・A モード |

hasami の測定には、[独自改善](../README.md#辞書)を適用した辞書を使っています。`ipadic` にも記号・単位・半角数字などの補正・追加があり、NEologd を含む 2 辞書には hasami 独自の用語・略語・日常語の追加と、誤読・発音・品詞・分割の修復を適用しています。各表の辞書名は元にした上流の組み合わせを示し、MeCab・Sudachi とは収録語彙や修復内容が異なります。

全行を 10 周ウォームアップし、10 周を計測する新しいプロセスを、順序を変えて 6 ラウンド実行しました。
全行解析は 1 周の中央値（各 60 標本、計 660 標本）です。ロードとロード＋最初の 1 行は各 6 標本。
API 区間は解析・表層・UTF-8 位置・checksum の消費を含み、入力読込と JSON 書式化は区間外です。
解析を呼ぶスレッドは 1 本、affinity は全 16 論理 CPU、優先度は通常です。
Java は `-Xms256m -Xmx1g`、GC/JIT の補助スレッドも通常動作のままです。

- **IQR ms（四分位範囲）**: 第3四分位数から第1四分位数を引いた値で、中央 50% の測定時間が収まる幅です。小さいほど、その範囲の測定時間のばらつきが小さくなります。
- **CV（変動係数）**: 標準偏差を平均時間で割った、単位のない値です。小さいほど、平均時間に対するばらつきが小さく、安定しています。`0.03` は標準偏差が平均時間の約 3% という意味です。

処理の速さは時間の中央値で判断します。IQR と CV は測定時間の安定性を示し、IQR は中央の測定値、CV は外れ値を含む全測定値のばらつきを反映します。

### ネイティブ API

| 実装・辞書 | ロード ms | ロード＋初回 ms | 全行解析 ms | IQR ms | CV |
| --- | ---: | ---: | ---: | ---: | ---: |
| hasami / IPAdic | 0.226 | 0.298 | 20.931 | 0.785 | 0.04 |
| hasami / IPAdic + NEologd | 0.221 | 0.316 | 23.385 | 0.832 | 0.03 |
| hasami / IPAdic + NEologd + SudachiDict | 0.217 | 0.288 | 22.742 | 1.152 | 0.04 |
| MeCab C / IPAdic | 0.476 | 0.507 | 14.912 | 0.579 | 0.04 |
| Sudachi Java / core A | 97.438 | 105.151 | 93.515 | 4.202 | 0.15 |
| sudachi.rs / core A | 35.069 | 35.137 | 68.236 | 2.119 | 0.04 |

### Python API

呼出し・トークンオブジェクトの生成と処理・UTF-8 変換・checksum の Python ループを含みます。モジュール import はロード区間の外です。

| 実装・辞書 | ロード ms | ロード＋初回 ms | 全行解析 ms | IQR ms | CV |
| --- | ---: | ---: | ---: | ---: | ---: |
| hasami Python / IPAdic | 0.196 | 0.274 | 218.928 | 3.965 | 0.01 |
| hasami Python / IPAdic + NEologd | 0.215 | 0.296 | 222.373 | 8.276 | 0.02 |
| hasami Python / IPAdic + NEologd + SudachiDict | 0.225 | 0.321 | 220.887 | 6.567 | 0.02 |
| mecab-python3 / IPAdic | 2.208 | 2.257 | 206.911 | 6.304 | 0.04 |
| SudachiPy / core A | 48.456 | 48.593 | 266.036 | 5.384 | 0.01 |

### プロセス全体の時間と最大メモリ

hyperfine は専用アダプタの起動・入力・ロード・全行解析・測定 JSON 出力までの中央値（warmup 2・10 回）です。
最大 Working Set は入力・辞書・runtime・warmup・全反復を含むプロセス全体の中央値（6 プロセス）。
初回だけの値ではなく、macOS/Linux の RSS と区別しています。

| 実装・辞書 | プロセス全体 ms | IQR ms | 最大 Working Set MiB |
| --- | ---: | ---: | ---: |
| hasami / IPAdic | 38.949 | 1.161 | 20.055 |
| hasami / IPAdic + NEologd | 59.164 | 1.523 | 59.484 |
| hasami / IPAdic + NEologd + SudachiDict | 61.148 | 1.203 | 64.963 |
| hasami Python / IPAdic | 384.416 | 3.630 | 34.369 |
| hasami Python / IPAdic + NEologd | 401.360 | 5.062 | 73.908 |
| hasami Python / IPAdic + NEologd + SudachiDict | 407.153 | 7.111 | 79.342 |
| MeCab C / IPAdic | 36.799 | 4.975 | 24.957 |
| mecab-python3 / IPAdic | 441.885 | 19.484 | 39.893 |
| Sudachi Java / core A | 551.198 | 7.924 | 295.418 |
| sudachi.rs / core A | 143.733 | 1.876 | 127.314 |
| SudachiPy / core A | 574.811 | 6.710 | 143.215 |

全 11 構成・5,302 行で、表層・UTF-8 位置・文字の欠落がないこと・件数・checksum の整合性を確認しました。ネイティブ/Python の 5 組では、表層・位置・品詞・読み・原形が全行一致しました。
キャッシュは検証と warmup で温まった条件です。計測プロセスを含む期間平均の全体 CPU 使用率は、中央値 8.9%、範囲 6.7〜21.9% でした。
外れ値は削除していません。Java の API の CV は 0.15 で変動が残っています。
hasami 独自の語彙追加を含め、辞書の語彙・修復・分割単位が異なるため、数値を辞書から切り離したエンジン単独の優劣には換算しません。
精度は自作の 6 文・25 トークンの fixture による回帰確認のみです。境界/span F1・品詞・原形は全構成で 100%、読みは hasami・MeCab で 100%、Sudachi で 89.5%（fixture で選んだ読みとの差）でした。品詞の分母は 25、読み・原形は句点を除く 19 トークンで、本文や一般文章の精度は未計測です。

## 2026-10-04 の API 比較

hasami v26.9.107、MeCab 0.996、mecab-python3 1.0.12、Sudachi Java 0.8.2、
sudachi.rs / SudachiPy 0.7.0 を『坊っちゃん』で比較した。
辞書・入力のハッシュ、全反復、hyperfine と RSS は [測定記録](measurements/analyzer-comparison-20261004/README.md)。
ページキャッシュは温まった条件で、各ライブラリを呼ぶ専用の実行器を測った。
上流 CLI の標準入力から通常のトークン出力までを測る下の過去値とは、区間が異なる。

同じ入力での [macOS 上の main ブランチの再測定](measurements/analyzer-comparison-20261004-main/README.md) と [Windows 上の正式版の比較](measurements/analyzer-comparison-20261005-windows/README.md) も参照してください。

## hasami bench の使い方

```bash
# 同じ文を繰り返す
hasami bench --dict dict/ipadic-neologd.hsd --text "東京都に住んでいる人々が増えている。" --iterations 100000

# 1 行 1 文のファイルの全行を解析する時間（ファイル全体を 3 回解析して最速の回）
hasami bench --dict dict/ipadic-neologd.hsd --file corpus.txt
```

以下は livedoor ニュースコーパスの本文 132,876 行（24.3MB）で測った過去値。
Apple M2（P コア 4 + E コア 4）。hasami の版と測定日時は当時の表に記録されておらず、最新版の比較には使わない。

## 過去値：解析速度（ライブラリ、1 スレッド）

`Analyzer::try_tokenize` を行ごとに呼んで全行を解析する時間（`hasami bench --file` と同じ。出力の書式化なし）。

| 辞書 | 時間 | 速度 |
|------|-----:|-----:|
| ipadic | 1.00s | 24 MB/s |
| ipadic-neologd | 1.29s | 19 MB/s |
| ipadic-neologd-sudachi | 1.34s | 18 MB/s |

## 過去値：CLI（標準入力 → MeCab 形式）

| | ipadic | ipadic-neologd-sudachi |
|---|---:|---:|
| MeCab 0.996（`mecab -b 1000000`） | 3.09s | — |
| hasami（`-j 1`） | 1.24s | 1.62s |
| hasami（既定。CPU の数だけ並列） | 0.43s | 0.49s |

表の値は、未知語の品詞を unk.def のテンプレートすべてから選ぶようにする（PR #14）前に測ったもの。テンプレートの数だけ
未知語のノードを作るので、解析の時間は約 15% 増えた（変更の前後を交互に走らせた CPU 時間。ipadic・推奨辞書とも）。
推奨辞書は、その前にカタカナの複合語の規則（PR #10）で未知語の候補が減って約 8% 速くなっている（ipadic は変わらない）。

辞書のロードは 3 辞書とも 1ms 未満（mmap。ロード時はヘッダと小さな表だけを検査する）。
計測の方法と、速くしたときに試したこと・見送ったことは [performance.md](performance.md)。
