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
<!-- standard:badges:end -->

---

hasami は、MeCab などの外部の解析エンジンを使わずに Rust で一から書いた日本語の形態素解析器です。MeCab 形式の CSV から独自の形式の辞書（`.hsd`）を作り、mmap でそのまま読み込んで解析します。

配布辞書は IPAdic と、それに NEologd・SudachiDict を足した 3 つです。hasami 独自の語彙を追加し、読み上げや品詞を手がかりにする処理（音声合成の読み、文章の検査など）で誤りの元になるエントリを修復・除去してから、リリースに添付しています。コマンドのほか、Rust・Python・C のライブラリとしても使えます。

**形態素解析には辞書（`.hsd`）が必要です。** crates.io と PyPI のパッケージには辞書を同梱していません。初回の解析前に、使う環境に合わせて推奨辞書をダウンロードしてください。文分割だけなら辞書は不要です。

## 機能

- **外部エンジンに依存しない**: MeCab や Sudachi を呼ばず、辞書の構築から解析までを hasami だけで行います
- **ラティスと Viterbi**: 辞書の語と未知語の候補をラティスに並べ、接続コストと単語コストの和が最小になる分け方を選びます
- **並列解析**: `hasami tokenize` は標準入力の行を CPU の数だけ並列に解析します。1 スレッドの API と Python バインディングの実測は [ベンチマーク](#ベンチマーク) にあります
- **読みと発音**: トークンごとに読みと発音を返します。数量の半角数字と、一文字の助数詞が付く全角の整数を位取りで読みます（10分 → ジュップン、1,000円 → センエン、１８歳 → ジュウハッサイ）。文脈で読みが変わる語（「他」「数」「何の」「こんな風に」「罰が当たる」など）、数詞と助数詞の音便（「三本」「一回」「三百」「何本」など）、位を省いた漢数字（五〇〇〇万ドル → ゴセンマンドル）、1〜2 文字の英字の略語（AI・PC など）も、解析の後で読みを直します
- **MeCab 形式の辞書から作る**: MeCab 形式の CSV と matrix.def・char.def・unk.def から辞書を作ります。配布辞書は IPAdic、IPAdic + NEologd、IPAdic + NEologd + SudachiDict の 3 つで、SudachiDict は IPAdic の品詞体系に写して足します。UniDic は手元でビルドできます
- **辞書のマージと修復**: 既存の辞書に MeCab 形式の CSV を足せます。`hasami repair` は、誤読や誤った品詞の元になるエントリを直すか取り除きます
- **すぐに読み込める辞書**: 辞書は mmap でそのまま参照する形式（.hsd v6）です。左右の文脈IDが同じ辞書では通常エントリを4バイトで格納します。読み込むときはヘッダと小さな表だけを検査し、本体は解析で触れたページだけを読みます
- **未知語の推定**: 文字の種類から未知語を推定します（char.def と unk.def を MeCab と同じ意味で読みます）。カタカナの複合語は辞書の語に分けます（「オススメ / アプリ」）
- **辞書の要らない文分割**: `hasami::sentence` は辞書を読み込まずに文の境界を求めます（feature なしで使え、依存もありません）。`Yahoo!ニュース`・`モーニング娘。` のように文末記号を含む語の内側では切りません
- **Rust・Python・C から使える**: Rust のライブラリ、Python バインディング（PyO3）、C FFI があります

## hasami を使ったツール

- [kotonoha](https://github.com/owayo/kotonoha): 音声合成に使うラベル・音素とトーン・韻律記号を生成する日本語韻律エンジンです。hasami をテキストの形態素解析に使っています。
- [noslop](https://github.com/owayo/noslop): 日本語の文章やコード内の文言から「AI 臭さ」や読みづらさを指摘する Linter です。hasami の文分割と形態素解析を使い、「の」の連鎖や連続漢字などを検査します。

## インストール

<!-- standard:install:start -->
### Cargo

Rust 1.98 以上が必要です。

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

[Releases](https://github.com/owayo/hasami/releases/latest) から自分の環境のアーカイブを取得して展開し、`hasami` を `PATH` の通った場所に置きます。各リリースには、取得したファイルを確かめるための `SHA256SUMS-<版>.txt` も添付しています。

| プラットフォーム | ファイル |
|---|---|
| Linux (x86_64, GNU) | `hasami-<版>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux (x86_64, musl) | `hasami-<版>-x86_64-unknown-linux-musl.tar.gz` |
| Linux (ARM64, GNU) | `hasami-<版>-aarch64-unknown-linux-gnu.tar.gz` |
| Linux (ARM64, musl) | `hasami-<版>-aarch64-unknown-linux-musl.tar.gz` |
| macOS (Apple Silicon) | `hasami-<版>-aarch64-apple-darwin.tar.gz` |
| Windows (x86_64) | `hasami-<版>-x86_64-pc-windows-msvc.zip` |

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

### 辞書の取得

`dict download` は実行している hasami と同じ版のリリースから辞書を取得し、サイズと SHA-256 を検証してから配置します。Rust と Python は同じ保存先を使います。通常は `~/.local/share/hasami/`、Windows では `%LOCALAPPDATA%\hasami\` です。保存先と検索先を変えるには `HASAMI_DATA_DIR` を設定します。特定の辞書ファイルを優先するには `HASAMI_DICT` にそのパスを指定します。

```bash
hasami dict download                    # 推奨辞書（ipadic-neologd-sudachi）を置き場所に置く
hasami dict path                        # 既定の辞書のパスを確認
hasami tokenize "形態素解析のテスト"    # --dict を省くと、置いた辞書を使う
```

開発時は `make dict-download` でこの版の辞書を `dict/` に取得します。本体のビルドに辞書入力 CSV は不要です。`make dict` で辞書を再構築するときは非公開の入力 CSV が必要です。取得方法と保存先は [配布辞書の説明](https://github.com/owayo/hasami/blob/main/docs/dictionaries.md) にあります。

## 使い方

### 形態素解析 (CLI)

```bash
# 辞書を置き場所に取っておけば --dict は要らない（下の例は --dict で辞書を指定する）
hasami dict download
hasami tokenize "東京都に住んでいる"

# MeCab形式で出力
hasami tokenize --dict dict/ipadic-neologd.hsd "東京都に住んでいる"

# 分かち書き
hasami tokenize --dict dict/ipadic-neologd.hsd --format wakachi "東京都に住んでいる"

# JSON形式
hasami tokenize --dict dict/ipadic-neologd.hsd --format json "東京都に住んでいる"

# 標準入力から
echo "形態素解析のテスト" | hasami tokenize --dict dict/ipadic-neologd.hsd

# --dict を省くと、環境変数 HASAMI_DICT → 置き場所（既定は ~/.local/share/hasami/）の *.hsd の順に辞書を探す
HASAMI_DICT=dict/ipadic-neologd-sudachi.hsd hasami tokenize "形態素解析のテスト"
hasami tokenize -d "$(hasami dict path ipadic)" "形態素解析のテスト"   # 置き場所の ipadic を使う

# 大量の行は並列に解析する（-j の既定は CPU の数。出力の順序は入力どおり。-j 1 で 1 スレッド）
hasami tokenize --dict dict/ipadic-neologd.hsd -j 4 < corpus.txt > corpus.mecab
```

MeCab 形式の出力は次のようになります（`ipadic-neologd.hsd`）。

```text
東京都	名詞,固有名詞,地域,一般,*,*,東京都,トウキョウト,トーキョート
に	助詞,格助詞,一般,*,*,*,に,ニ,ニ
住ん	動詞,自立,*,*,五段・マ行,連用タ接続,住む,スン,スン
で	助詞,接続助詞,*,*,*,*,で,デ,デ
いる	動詞,非自立,*,*,一段,基本形,いる,イル,イル
EOS
```

タブの後ろは品詞 4 列・活用型・活用形・原形・読み・発音の 9 列で、空の素性は `*` になります。

標準入力は行ごとに解析します（前後の空白を除き、空行は飛ばします）。空の入力は出力せず正常終了します。出力はまとめて書き出しますが、次の入力を待つ前にはそれまでの結果を書き出すので、1 行ずつ送って結果を読む使い方もできます。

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

アプリケーションから辞書を取得するには `download` feature で `hasami::download` を使えます。feature の選び方と版の固定、辞書の取得と埋め込み、文分割、品詞の正規化、並行解析は [Rust API](https://github.com/owayo/hasami/blob/main/docs/rust-api.md) にあります。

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

入れ方と API は [docs/python-api.md](docs/python-api.md) に、C から使うときの関数は [docs/c-api.md](docs/c-api.md) にあります。

### RubyGems

CLI の gem は Linux（glibc）の x86_64・ARM64、macOS の Apple Silicon、Windows の x64 RubyInstaller（UCRT）に対応しています。musl 環境では GitHub Releases の CLI アーカイブを利用できます。辞書は `hasami dict download` で取得します。

## 辞書

配布辞書は 3 つあり、リリースに添付しています（リポジトリには置いていません）。下表は 2026-10-27 のベンチマークで使った正式版 26.10.107 の配布辞書の大きさです（非圧縮 `.hsd`、MB は 1,000,000B）。

| 辞書 | 内容 | 大きさ | 推奨用途 |
|------|------|------:|---------|
| `ipadic` | IPAdic（独自補正・追加済み） | 16.5 MB | 軽量・基本用途 |
| `ipadic-neologd` | IPAdic（独自補正・追加済み）+ NEologd | 206.6 MB | 新語・固有名詞対応 |
| `ipadic-neologd-sudachi` | IPAdic（独自補正・追加済み）+ NEologd + SudachiDict | 221.0 MB | **推奨**（最大語彙） |

配布辞書には、hasami 独自の語彙追加と、読み・発音・品詞・分割の改善を適用しています。

- **語彙の追加**: 上流で不足している技術・業務・科学分野の用語や略語、日常語を、読み・発音・品詞付きで追加します。「深掘り」「腹落ち」のように意図した単位で分かれない語も補います
- **読み・発音の修復**: 誤読の原因になるエントリを修復・除去し、SudachiDict の読みから失われる長音の発音も補います
- **品詞の修正**: 「成果物」「可視化」など、固有名詞として登録された一般語を一般名詞などに直します。「ユースケース」など、個別の修正が必要な語は削除・追加エントリで補います
- **分割と記号・単位の改善**: 文や句を 1 語の名詞にするエントリや、数と単位をまとめた固有名詞エントリを除きます。未知の記号の扱いも調整し、`%`・`℃`・`㎏` などの単位に読みと助数詞の品詞を付けます

`ipadic` は記号・未知語の補正、単位・半角数字などの追加、誤読の原因になる外国人名エントリの除去を適用しています。`ipadic-neologd` と `ipadic-neologd-sudachi` は、これに加えて独自の用語・略語・日常語の追加と、上記の修復一式を適用しています。独自の追加・削除 CSV は非公開で管理していますが、改善済みの辞書は公開リリースから取得できます。

- [docs/dictionaries.md](docs/dictionaries.md): 取り方のオプション、置き場所、上流のソースからのビルド、手動での構築、辞書形式（.hsd）、配布辞書のライセンス
- [docs/dictionary-repair.md](docs/dictionary-repair.md): `hasami repair` の修復（文や句の名詞・数と単位の組の削除、一般語の固有名詞の降格、外国人名の除去）

## アーキテクチャ

```mermaid
flowchart TD
    IN[入力テキスト] --> TRIE["文字単位 Double-Array Trie<br/>辞書引き（共通接頭辞検索）"]
    TRIE --> UNK["文字分類<br/>未知語ノード生成"]
    UNK --> LAT["ラティス構築<br/>全候補をラティスに展開"]
    LAT --> VIT["Viterbi<br/>接続コスト + 単語コストで最適パス探索"]
    VIT --> OUT["トークン列<br/>最良パスの語だけ素性（品詞・活用・読み）を復号"]
```

空白と未知語の扱いは、MeCab と比べながら [docs/architecture.md](docs/architecture.md) で説明しています。

## ベンチマーク

推奨辞書から文分割の例外表 18,761 語を抽出する時間は、Windows で 3.57 秒から 0.64 秒に短縮しました（各 5 回の中央値）。最大メモリ使用量は 502 MiB から 143 MiB になりました。[配布辞書 3 種の測定条件と結果](docs/measurements/sentence-exceptions-20261128/README.md)

Windows 11 で `26.10.107` の Rust API を使い、夏目漱石『坊っちゃん』の 482 行を推奨辞書で解析した時間は、ウォームアップ後の中央値で 22.742 ms でした。辞書別の計測値や Python API の結果、他の解析器との比較は [ベンチマークの詳細](docs/benchmark.md) を参照してください。

## 開発

<!-- standard:dev:start -->
[mise](https://mise.jdx.dev/) が必要です。ツールの版は `mise.toml` で固定しています。

```bash
make setup   # ツールチェーン (mise) と依存を取得する
make ci      # CI と同じ検査 (書き換えない)
```

| コマンド | 説明 |
|---|---|
| `make setup` | ツールチェーン (mise) と依存を取得する |
| `make build` | デバッグ版をビルドする |
| `make release` | リリース版をビルドする |
| `make run` | デバッグ版を実行する (引数は ARGS="...") |
| `make test` | テストを実行する |
| `make lint` | clippy を警告ゼロで通す |
| `make fmt` | コードを整形する (書き換える) |
| `make fmt-check` | 整形済みかを確かめる (書き換えない) |
| `make check` | 整形と静的検査 (書き換えない) |
| `make ci` | CI と同じ検査 (書き換えない) |
| `make install` | リリース版を INSTALL_PATH (既定 /usr/local/bin) に入れる |
| `make uninstall` | INSTALL_PATH から取り除く |
| `make clean` | ビルド成果物を消す |

`make` でターゲットの一覧を表示します。リリースは GitHub Actions で行います (**Actions → Release → Run workflow**)。
<!-- standard:dev:end -->

clone したら、大きなファイルのコミットを止めるフックを一度入れてください。

```bash
make setup-hooks   # 50MB を超えるファイルをコミットしようとすると pre-commit が止める
```

`make dict` 系と UniDic の取得には git・curl・xz・unzip が要ります（mise では入れません）。ライブラリとして使う 3 つの構成の検査、Python バインディングのビルド、配布辞書を使うテスト、CI とリリースの流れは [docs/development.md](docs/development.md) にあります。

## ライセンス

<!-- standard:license:start -->
[MIT](LICENSE) AND [NAIST-2003](THIRD_PARTY_LICENSES.md) AND [Apache-2.0](LICENSE-APACHE-2.0) AND [BSD-3-Clause](THIRD_PARTY_LICENSES.md)
<!-- standard:license:end -->

コードは MIT です。ライブラリに埋め込む文分割の例外表（`src/sentence/builtin_exceptions.txt`）は、配布辞書の表層形から抽出したものです。元のデータは mecab-ipadic（NAIST-2003）・mecab-ipadic-NEologd（Apache-2.0）・SudachiDict（Apache-2.0。UniDic（BSD-3-Clause）を含む）です。hasami をリンクしたバイナリには、辞書を同梱しなくてもこの表が入るので、配布するときは [`src/sentence/builtin_exceptions.NOTICE`](src/sentence/builtin_exceptions.NOTICE) の表示を添えてください（詳細は [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)）。

配布辞書は IPAdic（NAIST-2003）・mecab-ipadic-NEologd（Apache-2.0）・SudachiDict（Apache-2.0）から作っています。辞書を再配布するときは、リリースに添付している `THIRD_PARTY_LICENSES.md` を一緒に配ってください。各辞書の著作権表示は [docs/dictionaries.md](docs/dictionaries.md) の「配布辞書のライセンス」にあります。
