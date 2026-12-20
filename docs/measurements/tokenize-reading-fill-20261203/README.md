# 英字と仮名の読みの補完の確保の計測（2026-12-03、定期点検）

結果と判断は [performance.md の 6 章](../../performance.md#6-英字と仮名の読みの補完の確保2026-12定期点検)。

## 条件

- Windows 11 Home 10.0.26300、AMD Ryzen 7 5700X（8 コア 16 論理 CPU）、Rust 1.98.1
- 版: 変更前は点検の前の `95d22cc`、変更後はこの点検の最後の版（varint・文字判定・補正の段のリファクタリング、テスト、
  この変更を含む）。どちらも `cargo build --release --locked`（版の表示はどちらも 26.12.100）
- 辞書: 配布辞書の `ipadic.hsd` と `ipadic-neologd-sudachi.hsd`（v6。両版で同じファイル）
- プロセス全体: `scripts/bench-tokenize.py` で論理 CPU 1 個（番号 2）に固定し、2 つの版を交互に 8 回走らせた（1 回目の
  ウォームアップは捨て、版の順は回ごとに反転）。指標は `bench --file` の Best pass（解析だけ。3 回の最速の回）と、
  `tokenize -f wakachi -j 1` の QueryProcessCycleTime のサイクル（辞書のロードと出力を含むプロセス全体。命令数ではない）
- 段ごと: 補正の段に rdtsc の区間を足した計測用ビルド（リポジトリには入れていない）を、変更前・変更後・見送った試作で
  交互に 7 回走らせた最小値。段は、文脈の読みの補正全体（`apply_contextual_readings_with_protection`）と、その中の
  トークンごとのループ
- 入力:
  - `issue`・`plain`・`idle`・`units`（`--case`、`--repeat 20`）: [tokenize-gating-20261107](../tokenize-gating-20261107/README.md)
    と同じ合成の入力
  - `docs10`（`--input`）: 点検の時点の AGENTS.md・README.md・docs/*.md の空行を除いて連結した 3,235 行（347,545 バイト）を
    10 回並べた 32,350 行。英字の語と Markdown の記号が多い
  - `corpus`（`--input`）: 青空文庫・国会会議録の手元のコーパス 13,402 行（4,108,421 バイト）。公開しないので入力と JSON は
    置いていない

計測の間もほかの作業のビルドやテストが走っていて、同じ版の 8 回の最大と最小の差は最小値の 17〜40% あった。比は最小値どうしで
出し、括弧に中央値どうしの比を添える。

## 結果

プロセス全体（最大 Working Set は中央値どうしの比）:

| 辞書 | 入力 | 解析だけ 変更前 | 変更後 | 解析だけの比 | 全体のサイクルの比 | 最大 Working Set |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| ipadic | issue | 0.687s | 0.683s | -0.6%（+0.8%） | -1.4%（+1.0%） | +0.3% |
| ipadic | plain | 0.429s | 0.428s | -0.2%（-1.4%） | -0.6%（-0.9%） | 0.0% |
| ipadic | idle | 0.426s | 0.424s | -0.5%（+1.4%） | -0.9%（-3.7%） | -0.2% |
| ipadic | units | 0.995s | 0.998s | +0.3%（+1.7%） | +1.4%（+0.4%） | +0.7% |
| ipadic | docs10 | 0.326s | 0.307s | -5.8%（-6.6%） | -4.5%（-5.7%） | +0.7% |
| ipadic | corpus | 0.298s | 0.297s | -0.3%（0.0%） | -1.6%（-0.9%） | -0.1% |
| ipadic-neologd-sudachi | issue | 0.750s | 0.750s | 0.0%（-1.0%） | +0.1%（+0.5%） | -1.3% |
| ipadic-neologd-sudachi | plain | 0.454s | 0.441s | -2.9%（-2.9%） | -2.3%（-0.8%） | +0.2% |
| ipadic-neologd-sudachi | idle | 0.442s | 0.438s | -0.9%（-1.7%） | +0.3%（+1.7%） | -0.5% |
| ipadic-neologd-sudachi | units | 0.788s | 0.788s | 0.0%（+0.1%） | -0.3%（+0.8%） | 0.0% |
| ipadic-neologd-sudachi | docs10 | 0.391s | 0.381s | -2.6%（-0.4%） | -0.8%（-4.9%） | -0.1% |
| ipadic-neologd-sudachi | corpus | 0.341s | 0.341s | 0.0%（-1.1%） | -0.1%（-1.9%） | 0.0% |

分かち書きの出力は、すべての入力・辞書・回で両版が同じだった。ばらつきを超えて速くなったのは ipadic の docs10 で、段ごとの
計測のループの減り（解析全体の 5.6% 分）と合う。ipadic-neologd-sudachi は Markdown の記号の多くに読みがあり、仮名の読みの
確認が効かないので、docs10 でも減りは解析全体の 1.5% 分にとどまり、ばらつきの中に入る。ほかの入力は英字の語と読みの空いた
記号が少なく、差はばらつきの中だった（遅くはなっていない）。

段ごと（百万 TSC、7 回の最小値。括弧は変更前との比）:

| 辞書・入力 | トークンごとのループ | 文脈の読みの補正全体 | 解析全体 |
| --- | ---: | ---: | ---: |
| ipadic・docs10 | 376 → 197（-47.6%） | 470 → 292（-37.9%） | 3,191 → 3,089（-3.2%） |
| ipadic・corpus | 77 → 73（-5.4%） | 156 → 151（-3.0%） | 2,979 → 2,963（-0.5%） |
| ipadic-neologd-sudachi・docs10 | 208 → 146（-29.9%） | 301 → 238（-20.9%） | 4,071 → 3,984（-2.1%） |
| ipadic-neologd-sudachi・corpus | 72 → 69（-3.7%） | 147 → 145（-1.5%） | 3,596 → 3,590（-0.1%） |

見送った試作（同じ方法の段ごとの計測。比はそれぞれの回の変更前との最小値どうし）:

| 試作 | 辞書・入力 | 段 | 比 |
| --- | --- | --- | ---: |
| 綴り読みの長さを先に数え、`String` を 1 回だけ確保する（`Arc` への写しは残る） | ipadic・docs10 | トークンごとのループ | -30.2%（同じ回で採った版は -35.3%） |
| 単位の段（`unit_piece`）で綴り読みを作らずに比べる | ipadic・units / ipadic-neologd-sudachi・units | 単位の合成 | -1.6% / +3.1% |
| 仮名の読みで全文字の字種を先に確かめる | ipadic・corpus | トークンごとのループ | +1.8%（採った先頭の字だけの版は -5.4%） |

出力の一致: 変更前（`95d22cc`）と変更後で、3 配布辞書（ipadic・ipadic-neologd・ipadic-neologd-sudachi）× 6 入力（上の 6 つ）の
18 通りすべてで、全トークンの全フィールド（`Token` の Debug 表示。単語コストを含む）の SHA-256 が一致した。

## 保存したもの

- `ipadic-{issue,plain,idle,units}.json`・`ipadic-neologd-sudachi-{issue,plain,idle,units}.json`: `scripts/bench-tokenize.py`
  の出力（入力・CLI・辞書の SHA-256、全標本、指標ごとの最小値・中央値・比）。docs10 と corpus の JSON は手元の入力のパスを
  含むので置いていない（数値は上の表）

再計測は、変更前後のリリースビルドと同じ配布辞書で次のように走らせる（入力・辞書ごと）。

```bash
mise exec -- python scripts/bench-tokenize.py --output out/ipadic-issue \
  --variant before=path/to/before/hasami=dict/ipadic.hsd \
  --variant after=target/release/hasami=dict/ipadic.hsd \
  --case issue --rounds 8 --cpu 2
```
