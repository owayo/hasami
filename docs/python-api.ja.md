# Python から使う

日本語 | [English](python-api.md)

`hasami-python/` は PyO3 で書いた Python バインディング。PyPI の配布名は `hasami-nlp`、モジュール名は `hasami`。

## インストール

CPython 3.9 以上に対応する。wheel の配布対象は Linux（glibc）の x86_64 と ARM64、macOS の Apple Silicon（ARM64）、Windows の x64。

形態素解析に必要な [配布辞書](dictionaries.ja.md)（`.hsd`）は wheel に含まれない。初回の解析前に、同じ Python 環境で辞書をダウンロードする。

```bash
python -m pip install hasami-nlp
python -m hasami dict download  # 推奨辞書を検証して配置する
python -m hasami dict path      # 既定の辞書のパスを表示する
```

`python -m hasami dict` は CLI の `hasami dict` と同じ引数で使える。Rust や CLI を別に入れる必要はない。
`python -m hasami dict list` で配置状況を確認できる。通信できない環境では、別途用意したファイルを
`python -m hasami dict install ipadic.hsd.zst` で検証・配置できる。

### ソースからビルドする

maturin と開発用の Python は `mise.toml` で固定している（`mise install` で入る）。`maturin develop` は有効にした仮想環境に入れる。

```bash
cd hasami-python
mise install
mise exec -- python -m venv .venv
source .venv/bin/activate
mise exec -- maturin develop --release
```

## 基本的な使い方

```python
import hasami

# ダウンロードした辞書を開く
analyzer = hasami.Analyzer()

# 形態素解析
tokens = analyzer.tokenize("東京都に住んでいる")
for token in tokens:
    print(f"{token.surface}\t{token.pos}")
```

`hasami.Analyzer()` は `HASAMI_DICT` が指定するファイルを優先し、未設定なら [辞書の保存先](dictionaries.ja.md#配布辞書) を探す。
`HASAMI_DATA_DIR` でダウンロード先と検索先をまとめて変えられる。
手元のファイルを直接使う場合は `hasami.Analyzer("dict/ipadic.hsd")` のようにパスを渡す。
パスを省略して辞書が見つからない場合は `FileNotFoundError` になる。解析時に自動でダウンロードはしない。

## 辞書マージ (Python)

```python
builder = hasami.DictBuilder()
builder.load_hsd("dict/ipadic.hsd")    # 既存辞書をロード
builder.add_csv_dir("./extra/")        # CSVを追加
builder.build("merged.hsd")           # 新しい辞書を保存
```

## 分かち書き

```python
print(analyzer.wakachi("東京都に住んでいる"))
# => 東京都 に 住ん で いる
```

## 並行解析（Python マルチスレッド）

`tokenize` 系メソッドは内部で GIL を解放するため、複数スレッドで真の並列処理が可能です。`clone_for_worker()` で辞書を共有しつつ、スレッドごとにワークスペースを独立化します。

```python
import hasami
from concurrent.futures import ThreadPoolExecutor

analyzer = hasami.Analyzer()
analyzer.prewarm()  # 解析で触れる辞書のページを先に読み込む（初回の待ちを避ける）

def tokenize_one(args):
    worker, text = args
    return [t.surface for t in worker.tokenize(text)]

# ワーカーごとにクローン（辞書はゼロコピー共有）
texts = ["文1", "文2", "文3", "文4"]
workers = [analyzer.clone_for_worker() for _ in texts]

with ThreadPoolExecutor(max_workers=4) as ex:
    results = list(ex.map(tokenize_one, zip(workers, texts)))
```

## Token オブジェクトの属性

```python
token = analyzer.tokenize("猫")[0]
token.surface        # 表層形: "猫"
token.pos            # 品詞: "名詞,一般,*,*"
token.conj_type      # 活用型: ""（活用しない語・未知語は空文字列。動詞なら "五段・カ行イ音便" など）
token.conj_form      # 活用形: ""（動詞なら "連用形" など）
token.base_form      # 原形: "猫"
token.reading        # 読み: "ネコ"
token.pronunciation  # 発音: "ネコ"
token.start          # 開始バイト位置: 0
token.end            # 終了バイト位置: 3
token.word_cost      # 単語コスト: 3987
token.is_known       # 辞書語かどうか: True
token.coarse_pos     # 辞書の品詞体系をそろえた粗い品詞: "Noun"（Rust の CoarsePos の名前）
token.is_negation    # 否定の形態素か: False
token.mora_count     # モーラ数: 2
```

辞書が壊れていて解析中に不正な参照を見つけたときは `ValueError`、辞書ファイルを開けないときは `IOError` を送出する。
