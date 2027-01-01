# 辞書の CSV 出力で使う文字列と処理時間（2027-01-02）

推奨辞書の `hasami export` は、4,999,420 件を同じ順序、同じ内容で書き出す時間が
中央値で 3.565 秒から 2.576 秒に短くなった。最大 Working Set はどちらも約 356 MiB だった。

## 変更した処理

以前の `write_lexicon_csv` は `Dictionary::for_each_entry` で各行の `DictEntry` を作り、
書いた直後に捨てていた。CSV では行を書き終えるまで文字列を参照できればよい。
`for_each_lexicon_row` は表層形や UTF-8 の文字列を借り、詰めたカタカナだけを
原形・読み・発音の 3 本の `String` に復号する。省略した原形には表層形を、発音には読みを使う。
表層形をバイト順に並べるための一覧と辞書のマッピングは引き続き必要になる。

一時的な計測用の実行ファイルで `System` を包む `GlobalAlloc` を使い、
辞書を開いた後の `alloc` 呼び出しを数えた。出力先は `std::io::sink()`。
表層形だけを順不同で列挙する `for_each_surface` は推奨辞書で 14 回、
受け取った値をその場で破棄する `for_each_entry` は 21,946,298 回だった。
後者と CSV の差が 1 回だったため、行の組み立てを調べた。

| CSV の書き出し | エントリ数 | 変更前の確保回数 | 変更後の確保回数 |
| --- | ---: | ---: | ---: |
| IPAdic | 390,861 | 1,536,578 | 61 |
| 推奨辞書 | 4,999,420 | 21,946,299 | 77 |

`repair` や `merge` が使う `for_each_entry` は値を保持できる仕様を保った。
接頭辞検索、最小コスト候補の選択、全件列挙、検証、CSV 出力は
`EntrySlice::visit_group` で同じ表層形の群をたどる。末尾の印が無い場合も同じ場所で検出する。

## CLI の比較

Windows 11 x64、Ryzen 7 5700X、Rust 1.100.1、Python 3.13.18。
`de74f59` と `f9cc1d3` のコードをそれぞれ `make release` でビルドし、
[v26.12.107 の配布辞書](https://github.com/owayo/hasami/releases/tag/v26.12.107)で測った。
各組で双方を 1 回ずつウォームアップし、先に動かす版を毎回入れ替えた。
経過時間はプロセス起動とファイル入出力を含む。括弧内は最小〜最大。CPU 時間と最大 Working Set も中央値。

| 辞書・操作 | 各版の回数 | 変更前 ms | 変更後 ms | 経過時間の変化 | CPU ms 前 → 後 | 最大 Working Set MiB 前 → 後 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| IPAdic・CSV | 15 | 242.7（216.6〜298.4） | 171.3（147.0〜192.2） | −29.4% | 234 → 156 | 24.34 → 24.32 |
| 推奨辞書・CSV | 7 | 3564.8（3451.0〜3752.5） | 2575.6（2523.9〜3298.6） | −27.7% | 3422 → 2547 | 355.57 → 355.55 |
| IPAdic・全件検証 | 15 | 87.5（84.0〜123.7） | 95.3（84.8〜115.0） | +8.9% | 94 → 78 | 27.83 → 28.04 |
| 推奨辞書・全件検証 | 7 | 1785.7（1715.8〜2020.7） | 1782.9（1568.9〜2443.0） | −0.2% | 1719 → 1703 | 368.07 → 367.99 |
| IPAdic・全件検証、論理 CPU 2 固定 | 51 | 119.4（91.7〜294.1） | 103.7（91.4〜308.6） | −13.2% | 109 → 94 | 28.04 → 27.97 |

CSV は両辞書とも変更後の最大値が変更前の最小値を下回った。IPAdic の全件検証では
CPU を固定した再測定で差の向きが変わり、時間の範囲も重なった。全件検証の速度に一貫した変化は確認できなかった。

推奨辞書で Issue #119 の入力を 3 回並べた 18,000 行も論理 CPU 2 で 7 回ずつ測った。
分かち書きの経過時間は中央値で 319.3 → 313.0 ms、`bench` の解析時間（Best pass）は
254 → 253 ms。後者のプロセス全体の時間は 1106.6 → 1114.7 ms、サイクル数は双方とも約 35.2 億だった。
分かち書きは全回で一致した。

## 再測定

変更前後の実行ファイルを `before.exe`、`after.exe` として用意し、各コマンドをリポジトリのルートで実行する。

```powershell
mise exec -- python scripts/bench-dictionary-tooling.py --before before.exe --after after.exe --dict dict/ipadic.hsd --job export --job verify --rounds 15 --output out/ipadic/raw.jsonl
mise exec -- python scripts/bench-dictionary-tooling.py --before before.exe --after after.exe --dict dict/ipadic-neologd-sudachi.hsd --job export --job verify --rounds 7 --output out/recommended/raw.jsonl
mise exec -- python scripts/bench-tokenize.py --variant before=before.exe=dict/ipadic-neologd-sudachi.hsd --variant after=after.exe=dict/ipadic-neologd-sudachi.hsd --case issue --repeat 3 --rounds 7 --output out/tokens
```

追加の全件検証は最初のコマンドを `--job verify --rounds 51` のみにし、出力先を変えた。
Python のプロセスに `SetProcessAffinityMask` でマスク 4 を設定してから実行し、子プロセスに引き継いだ。

各回の記録は [IPAdic](ipadic.jsonl)、[推奨辞書](recommended.jsonl)、
[CPU 固定の全件検証](ipadic-verify-cpu2.jsonl)、[解析](bench-tokenize.json) にある。
CSV は毎回 SHA-256 を照合した。全件検証は所要時間の行を除いた報告を比較した。
別に配布辞書 3 種で標準出力に出した CSV 全件と、README の空行を除いた各行と数量の例文を合わせた
1,197 行の `tokenize -f json -j 1` の結果が、変更前後でそれぞれバイト単位で一致した。
