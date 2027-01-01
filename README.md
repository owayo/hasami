<p align="center">
  <img src="docs/images/app.png" width="128" alt="hasami">
</p>

<h1 align="center">hasami</h1>

<p align="center">
  MeCab 形式の辞書（IPAdic・NEologd・SudachiDict）に対応して読み・発音まで返し、辞書なしで動く文分割も備えた Rust 製の高速な日本語形態素解析エンジン
</p>

<!-- standard:badges:start -->
<h3 align="center">対応プラットフォーム</h3>

<p align="center">
  <img src="https://img.shields.io/badge/Linux-FCC624?logo=linux&amp;logoColor=black" alt="Linux">
  <img src="https://img.shields.io/badge/macOS-000000?logo=apple&amp;logoColor=white" alt="macOS">
  <img src="https://img.shields.io/badge/Windows-0078D6" alt="Windows">
</p>

<p align="center">
  <a href="https://github.com/owayo/hasami/actions/workflows/ci.yml"><img src="https://github.com/owayo/hasami/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/owayo/hasami/releases/latest"><img src="https://img.shields.io/github/v/release/owayo/hasami" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/owayo/hasami" alt="License"></a>
  <a href="https://crates.io/crates/hasami-nlp"><img src="https://img.shields.io/crates/v/hasami-nlp" alt="crates.io"></a>
  <a href="https://rubygems.org/gems/hasami-nlp"><img src="https://img.shields.io/gem/v/hasami-nlp" alt="RubyGems"></a>
</p>

<p align="center">
  <a href="README.md">日本語</a> |
  <a href="README.en.md">English</a>
</p>
<!-- standard:badges:end -->

---

hasami は日本語の文を単語に分け、品詞、原形、読み、発音を返します。たとえば「東京都に住んでいる」の「住ん」から、原形の「住む」と読みの「スン」が分かります。コマンドのほか、Rust・Python・C からも使えます。

**形態素解析には辞書（`.hsd`）が必要です。** crates.io と PyPI のパッケージには辞書を同梱していません。初回は[クイックスタート](#クイックスタート)の手順で推奨辞書を取得してください。文分割だけなら辞書は不要です。

## 機能

| 機能 | 説明 |
| --- | --- |
| 外部エンジンに依存しない | MeCab や Sudachi を呼ばず、辞書の構築から解析までを hasami だけで行います |
| 並列解析 | `hasami tokenize` は標準入力の行を CPU の数だけ並列に解析します。1 スレッドの API と Python バインディングの実測は [ベンチマーク](#ベンチマーク) にあります |
| 読みと発音 | トークンごとに読みと発音を返します。数量の半角数字と、一文字の助数詞が付く全角の整数を位取りで読みます（10分 → ジュップン、1,000円 → センエン、１８歳 → ジュウハッサイ）。文脈で読みが変わる語（「他」「数」「何の」「こんな風に」「罰が当たる」など）、数詞と助数詞の音便（「三本」「一回」「三百」「何本」など）、位を省いた漢数字（五〇〇〇万ドル → ゴセンマンドル）、1〜2 文字の英字の略語（AI・PC など）も、解析の後で読みを直します |
| MeCab 形式の辞書から作る | MeCab 形式の CSV と matrix.def・char.def・unk.def から辞書を作ります。配布辞書は IPAdic、IPAdic + NEologd、IPAdic + NEologd + SudachiDict の 3 つで、SudachiDict は IPAdic の品詞体系に写して足します。UniDic は手元でビルドできます |
| 辞書のマージと修復 | 既存の辞書に MeCab 形式の CSV を足せます。`hasami repair` は、誤読や誤った品詞の元になるエントリを直すか取り除きます |
| 辞書の読み込み | `.hsd` ファイルを mmap で開き、解析に必要なページだけを読みます |
| 未知語の推定 | 文字の種類から未知語を推定します（char.def と unk.def を MeCab と同じ意味で読みます）。カタカナの複合語は辞書の語に分けます（「オススメ / アプリ」） |
| 辞書の要らない文分割 | `hasami::sentence` は辞書を読み込まずに文の境界を求めます（feature なしで使え、依存もありません）。`Yahoo!ニュース`・`モーニング娘。` のように文末記号を含む語の内側では切りません |
| Rust・Python・C から使える | Rust のライブラリ、Python バインディング（PyO3）、C FFI があります |

## hasami を使ったツール

- [kotonoha](https://github.com/owayo/kotonoha) は、日本語の音声合成に使うラベル・音素・トーン・韻律記号を生成します。入力文の形態素解析に hasami を使っています。
- [noslop](https://github.com/owayo/noslop) は、日本語の文章やコード内の文言から「AI 臭さ」や読みづらさを指摘します。hasami の文分割と形態素解析を使い、「の」の連鎖や連続漢字などを検査します。

## 動作環境

CLI は Linux（x86_64・ARM64、それぞれ GNU と musl）、macOS（Apple Silicon）、Windows（x86_64）で動作します。Cargo からインストールする場合は Rust 1.100 以上が必要です。Python では CPython 3.9 以上を使います。

## インストール

<!-- standard:install:start -->
### Cargo

Rust 1.100 以上が必要です。

```bash
cargo install hasami-nlp --locked
```

### RubyGems

```bash
gem install hasami-nlp
```

### PyPI

```bash
pip install hasami-nlp
```

### GitHub Releases から

[Releases](https://github.com/owayo/hasami/releases/latest) から自分の環境のアーカイブを取得して展開し、`hasami` を `PATH` の通った場所に置きます。各リリースには、取得したファイルを確かめるための `SHA256SUMS-<バージョン>.txt` も添付しています。

| プラットフォーム | ファイル |
|---|---|
| Linux (x86_64, GNU) | `hasami-<バージョン>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux (x86_64, musl) | `hasami-<バージョン>-x86_64-unknown-linux-musl.tar.gz` |
| Linux (ARM64, GNU) | `hasami-<バージョン>-aarch64-unknown-linux-gnu.tar.gz` |
| Linux (ARM64, musl) | `hasami-<バージョン>-aarch64-unknown-linux-musl.tar.gz` |
| macOS (Apple Silicon) | `hasami-<バージョン>-aarch64-apple-darwin.tar.gz` |
| Windows (x86_64) | `hasami-<バージョン>-x86_64-pc-windows-msvc.zip` |

macOS でブラウザから取得した場合は、実行の前に隔離属性を外します: `xattr -d com.apple.quarantine hasami`。

### ソースから

[mise](https://mise.jdx.dev/) が必要です (Rust のツールチェーンは `mise.toml` で固定しています)。

```bash
git clone https://github.com/owayo/hasami.git
cd hasami
make install
```

`make install` は `/usr/local/bin` に入れます。場所を変えるときは `INSTALL_PATH` を指定します (例: `make install INSTALL_PATH="$HOME/.local/bin"`)。
<!-- standard:install:end -->

## クイックスタート

CLI を使う場合は、次の 3 行で推奨辞書 `ipadic-neologd-sudachi` を取得し、保存先を確認してから最初の文を解析できます。Python だけで試す場合は [Python と C](#python-と-c) に進んでください。

```bash
hasami dict download
hasami dict path
hasami tokenize "形態素解析のテスト"
```

`dict download` は実行中の hasami と同じ版の辞書を取得し、サイズと SHA-256 を確かめてから保存します。Rust と Python は同じ保存先を使います。通常は `~/.local/share/hasami/`、Windows では `%LOCALAPPDATA%\hasami\` です。保存先と検索先は `HASAMI_DATA_DIR` で変更できます。

## 使い方

### 形態素解析 (CLI)

```bash
# MeCab 形式（既定）、分かち書き、JSON
hasami tokenize "東京都に住んでいる"
hasami tokenize --format wakachi "東京都に住んでいる"
hasami tokenize --format json "東京都に住んでいる"

# 標準入力を行ごとに解析する
echo "形態素解析のテスト" | hasami tokenize
hasami tokenize -j 4 < corpus.txt > corpus.mecab
```

別の辞書を試すには、名前を指定して取得します。`--dict`（`-d`）を省くと、まず環境変数 `HASAMI_DICT` を確認します。未設定なら保存先から既定の辞書を選びます。

```bash
hasami dict download ipadic-neologd
hasami tokenize --dict "$(hasami dict path ipadic-neologd)" "東京都に住んでいる"
```

この例の MeCab 形式の出力です。

```text
東京都	名詞,固有名詞,地域,一般,*,*,東京都,トウキョウト,トーキョート
に	助詞,格助詞,一般,*,*,*,に,ニ,ニ
住ん	動詞,自立,*,*,五段・マ行,連用タ接続,住む,スン,スン
で	助詞,接続助詞,*,*,*,*,で,デ,デ
いる	動詞,非自立,*,*,一段,基本形,いる,イル,イル
EOS
```

タブの後ろは品詞 4 列・活用型・活用形・原形・読み・発音の 9 列で、空の素性は `*` になります。

標準入力は前後の空白を取り除き、空行を飛ばして解析します。`-j` でスレッド数を指定できます（既定は CPU の数）。`-j 1` なら 1 スレッドで処理します。並列でも出力は入力順です。空の入力は出力せず正常終了します。出力はまとめて書き出しますが、次の入力を待つ前にはそれまでの結果を書き出すので、1 行ずつ送って結果を読む使い方もできます。

辞書の全エントリを MeCab 形式の CSV（13 列）に書き出すには、`hasami export --dict "$(hasami dict path)" --output lex.csv` を使います。`--output` を省くと、CSV を標準出力に、件数と所要時間を標準エラー出力に送ります。表層形のバイト順に並び、同じ表層形のエントリは辞書内の順序を保ちます。

### Rust

crates.io のパッケージ名は `hasami-nlp` です。依存に `hasami` という名前を付けて使います。

```toml
[dependencies]
# 解析まで（Analyzer・Dictionary・Token と sentence）。依存は memmap2 と bytemuck だけになる
hasami = { package = "hasami-nlp", version = "26", default-features = false, features = ["analyzer"] }
```

Cargo.toml に依存を追加しただけでは CLI や辞書は入りません。初回は [インストール](#インストール) の手順で CLI を入れ、`hasami dict download` で推奨辞書 `ipadic-neologd-sudachi.hsd` を取得します。

```rust
use hasami::Analyzer;

fn main() -> Result<(), hasami::DictError> {
    let mut analyzer = Analyzer::load_default()?;
    for token in analyzer.tokenize("東京都に住んでいる") {
        println!("{}\t{}\t{}", token.surface, token.pos, token.reading);
    }
    Ok(())
}
```

アプリケーションから辞書を取得するには `download` feature で `hasami::download` を使えます。feature の選び方と版の固定、辞書の取得と埋め込み、文分割、品詞の正規化、並行解析は [Rust API](docs/rust-api.ja.md) にあります。

### Python と C

CPython 3.9 以上で PyPI からインストールし、同じ Python で辞書をダウンロードします。別途 CLI を入れる必要はありません。

```bash
python -m hasami dict download
python -m hasami dict path
```

```python
import hasami

analyzer = hasami.Analyzer()

tokens = analyzer.tokenize("東京都に住んでいる")
for token in tokens:
    print(f"{token.surface}\t{token.pos}")
```

[Python API](docs/python-api.ja.md) ではインストール方法と各クラスを、[C API](docs/c-api.ja.md) では関数と使用例を紹介します。

### RubyGems

CLI の gem は Linux（glibc）の x86_64・ARM64 と macOS の Apple Silicon に対応しています。Windows では x64 RubyInstaller（UCRT）を使います。musl 環境では GitHub Releases の CLI アーカイブを利用できます。辞書は `hasami dict download` で取得します。

## 辞書

[GitHub Releases](https://github.com/owayo/hasami/releases/latest) で 3 種類の辞書を配布しています。表の大きさは展開後の[測定例](docs/benchmark.ja.md#測定に使った辞書)です（1 MB は 1,000,000 バイト）。

| 辞書 | 内容 | 大きさ | 推奨用途 |
|------|------|------:|---------|
| `ipadic` | IPAdic（独自補正・追加済み） | 15.7 MB | 軽量・基本用途 |
| `ipadic-neologd` | IPAdic（独自補正・追加済み）+ NEologd | 196.6 MB | 新語・固有名詞対応 |
| `ipadic-neologd-sudachi` | IPAdic（独自補正・追加済み）+ NEologd + SudachiDict | 210.8 MB | **推奨**（最大語彙） |

配布辞書には、hasami 独自の語彙追加と、読み・発音・品詞・分割の改善を適用しています。

| 補正 | 内容 |
| --- | --- |
| 語彙の追加 | 上流で不足している技術・業務・科学分野の用語や略語、日常語を、読み・発音・品詞付きで追加します。「深掘り」「腹落ち」のように意図した単位で分かれない語も補います |
| 読み・発音の修復 | 誤読の原因になるエントリを修復・除去し、SudachiDict の読みから失われる長音の発音も補います |
| 品詞の修正 | 「成果物」「可視化」など、固有名詞として登録された一般語を一般名詞などに直します。「ユースケース」など、個別の修正が必要な語は削除・追加エントリで補います |
| 分割と記号・単位の改善 | 文や句を 1 語の名詞にするエントリや、数と単位をまとめた固有名詞エントリを除きます。未知の記号の扱いも調整し、`%`・`℃`・`㎏` などの単位に読みと助数詞の品詞を付けます |

`ipadic` は記号・未知語の補正、単位・半角数字などの追加、誤読の原因になる外国人名エントリの除去を適用しています。`ipadic-neologd` と `ipadic-neologd-sudachi` は、これに加えて独自の用語・略語・日常語の追加と、上記の修復一式を適用しています。独自の追加・削除 CSV は非公開で管理していますが、改善済みの辞書は公開リリースから取得できます。

- [辞書ガイド](docs/dictionaries.ja.md)では、辞書の取得方法と保存先、ソースからのビルド、辞書形式（`.hsd`）、配布辞書のライセンスを説明します。
- [辞書の修復](docs/dictionary-repair.ja.md)では、`hasami repair` で文や句、数と単位の組、外国人名を除く方法や、固有名詞として登録された一般語を直す方法を説明します。

[解析の仕組み](docs/architecture.ja.md)では、辞書の検索からトークンの出力までの流れと、空白や未知語の扱いを説明しています。

## ベンチマーク

Apple M2（24 GiB、macOS 27.3.1）で夏目漱石『坊っちゃん』の 482 行（265,281 バイト）を 1 スレッドで解析しました。表はウォームアップ後に全行を解析した時間の中央値です。Python の時間にはトークンの生成、属性の取得、検査値の計算も含みます。

| 辞書 | Rust | Python |
| --- | ---: | ---: |
| `ipadic` | 20.866 ms | 291.193 ms |
| `ipadic-neologd` | 24.383 ms | 273.559 ms |
| `ipadic-neologd-sudachi` | 26.131 ms | 246.944 ms |

測定中にマシンの負荷が変動しました。[MeCab・Sudachi との比較](docs/benchmark.ja.md)には、測定値のばらつき、初回の所要時間、最大メモリ使用量、分割と読みの回帰テストの結果も載せています。[測定条件・生データ・再集計手順](docs/measurements/analyzer-comparison-20261226/README.ja.md)も参照してください。

### 辞書ツール

推奨辞書から文分割の例外表 18,761 語を抽出する時間は、Windows で 3.57 秒から 0.64 秒に短縮しました（各 5 回の中央値）。最大メモリ使用量は 502 MiB から 143 MiB になりました。[配布辞書 3 種の測定条件と結果](docs/measurements/sentence-exceptions-20261128/README.ja.md)

ビルドやテストの手順、辞書の作成方法は [開発ガイド](docs/development.ja.md) にあります。

## ライセンス

<!-- standard:license:start -->
[MIT](LICENSE) AND [NAIST-2003](THIRD_PARTY_LICENSES.md) AND [Apache-2.0](LICENSE-APACHE-2.0) AND [BSD-3-Clause](THIRD_PARTY_LICENSES.md)
<!-- standard:license:end -->

コードは MIT です。ライブラリに埋め込む文分割の例外表（`src/sentence/builtin_exceptions.txt`）は、配布辞書の表層形から抽出したものです。元のデータは mecab-ipadic（NAIST-2003）・mecab-ipadic-NEologd（Apache-2.0）・SudachiDict（Apache-2.0。UniDic（BSD-3-Clause）を含む）です。hasami をリンクしたバイナリには、辞書を同梱しなくてもこの表が入るので、配布するときは [`src/sentence/builtin_exceptions.NOTICE`](src/sentence/builtin_exceptions.NOTICE) の表示を添えてください（詳細は [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)）。

配布辞書は IPAdic（NAIST-2003）・mecab-ipadic-NEologd（Apache-2.0）・SudachiDict（Apache-2.0）から作っています。辞書を再配布するときは、リリースに添付している `THIRD_PARTY_LICENSES-<バージョン>.md` を一緒に配ってください。各辞書の著作権表示は [配布辞書のライセンス](docs/dictionaries.ja.md#配布辞書のライセンス)にあります。
