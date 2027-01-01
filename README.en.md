<p align="center">
  <img src="docs/images/app.png" width="128" alt="hasami">
</p>

<h1 align="center">hasami</h1>

<p align="center">
  A Japanese morphological analyzer in Rust with MeCab-compatible dictionaries (IPAdic, NEologd, and SudachiDict), readings, pronunciations, and dictionary-free sentence splitting
</p>

<!-- standard:badges:start -->
<h3 align="center">Supported Platforms</h3>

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

hasami splits Japanese text into words and returns each word’s part of speech, base form, reading, and pronunciation. For example, in 「東京都に住んでいる」 (“I live in Tokyo”), it identifies 「住ん」 as a form of 「住む」 and gives the reading 「スン」. You can use the command line or call hasami from Rust, Python, or C.

**Morphological analysis requires a dictionary (`.hsd`).** The crates.io and PyPI packages ship without one. Follow the [quick start](#quickstart) to download the recommended dictionary. Sentence splitting works without a dictionary.

## Features

| Feature | Description |
| --- | --- |
| Standalone analysis | hasami builds dictionaries and analyzes text without calling MeCab or Sudachi. |
| Parallel processing | `hasami tokenize` processes lines from standard input in parallel, using one thread per CPU by default. See the [benchmarks](#benchmarks) for single-threaded Rust and Python results. |
| Readings and pronunciations | hasami reads numbers with counters, including full-width integers followed by a single-character counter (10分 → ジュップン, 1,000円 → センエン, １８歳 → ジュウハッサイ). It also adjusts readings in context (他, 数, 何の, こんな風に, 罰が当たる), sound changes in counter phrases (三本, 一回, 三百, 何本), numbers written with kanji digits (五〇〇〇万ドル → ゴセンマンドル), and short abbreviations such as AI and PC. |
| MeCab dictionary support | Build dictionaries from MeCab CSV files, `matrix.def`, `char.def`, and `unk.def`. Three ready-made dictionaries combine IPAdic with optional NEologd and SudachiDict entries. hasami maps SudachiDict tags to the IPAdic tag set. You can also build UniDic locally. |
| Dictionary merging and repair | Add MeCab CSV entries to an existing dictionary. `hasami repair` corrects or removes entries that cause reading and tagging errors. |
| Memory-mapped dictionaries | hasami opens `.hsd` files with mmap and reads pages as the analyzer needs them. |
| Unknown words | hasami uses character classes and MeCab’s `char.def` and `unk.def` rules to infer unknown words. It can split katakana compounds into known words, such as 「オススメ / アプリ」. |
| Sentence splitting | `hasami::sentence` works without a dictionary or dependencies when default features are disabled. It keeps names such as `Yahoo!ニュース` and `モーニング娘。` intact despite the punctuation. |
| Language interfaces | Use the Rust library, the PyO3 bindings for Python, or the C API. |

## Tools that use hasami

- [kotonoha](https://github.com/owayo/kotonoha) uses hasami for morphological analysis when generating Japanese speech synthesis labels, phonemes, tones, and prosody markers.
- [noslop](https://github.com/owayo/noslop) checks Japanese prose and text in source code for formulaic language and readability issues. It uses hasami to split sentences and detect repeated particles such as 「の」 and long runs of kanji.

## Requirements

The CLI runs on Linux (x86_64 and ARM64, both GNU and musl), macOS (Apple Silicon), and Windows (x86_64). Installing with Cargo requires Rust 1.100 or later. The Python package requires CPython 3.9 or later.

## Installation

<!-- standard:install:start -->
### Cargo

Requires Rust 1.100 or later.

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

### From GitHub Releases

Download the archive for your platform from [Releases](https://github.com/owayo/hasami/releases/latest), extract it, and put `hasami` on your `PATH`. Each release also includes `SHA256SUMS-<version>.txt` for checking the downloads.

| Platform | Archive |
|---|---|
| Linux (x86_64, GNU) | `hasami-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux (x86_64, musl) | `hasami-<version>-x86_64-unknown-linux-musl.tar.gz` |
| Linux (ARM64, GNU) | `hasami-<version>-aarch64-unknown-linux-gnu.tar.gz` |
| Linux (ARM64, musl) | `hasami-<version>-aarch64-unknown-linux-musl.tar.gz` |
| macOS (Apple Silicon) | `hasami-<version>-aarch64-apple-darwin.tar.gz` |
| Windows (x86_64) | `hasami-<version>-x86_64-pc-windows-msvc.zip` |

On macOS, if you downloaded the archive with a browser, remove the quarantine attribute before running it: `xattr -d com.apple.quarantine hasami`.

### From Source

Requires [mise](https://mise.jdx.dev/) (the Rust toolchain is pinned in `mise.toml`).

```bash
git clone https://github.com/owayo/hasami.git
cd hasami
make install
```

`make install` installs to `/usr/local/bin`. Set `INSTALL_PATH` to change it (for example `make install INSTALL_PATH="$HOME/.local/bin"`).
<!-- standard:install:end -->

## Quickstart

Run these commands to download the recommended `ipadic-neologd-sudachi` dictionary, check its location, and analyze your first sentence. If you only use Python, skip to [Python and C](#python-and-c).

```bash
hasami dict download
hasami dict path
hasami tokenize "形態素解析のテスト"
```

`dict download` fetches the dictionary from the matching hasami release and checks its size and SHA-256 before installing it. Rust and Python share the same directory, usually `~/.local/share/hasami/` or `%LOCALAPPDATA%\hasami\` on Windows. Set `HASAMI_DATA_DIR` to change where hasami stores and looks for dictionaries.

## Usage

### Tokenize text from the command line

```bash
# MeCab format (default), space-separated words, and JSON
hasami tokenize "東京都に住んでいる"
hasami tokenize --format wakachi "東京都に住んでいる"
hasami tokenize --format json "東京都に住んでいる"

# Process standard input one line at a time
echo "形態素解析のテスト" | hasami tokenize
hasami tokenize -j 4 < corpus.txt > corpus.mecab
```

To try a different dictionary, download it by name. hasami checks `--dict` (`-d`) first, then `HASAMI_DICT`, then the default dictionary in the data directory.

```bash
hasami dict download ipadic-neologd
hasami tokenize --dict "$(hasami dict path ipadic-neologd)" "東京都に住んでいる"
```

The last command produces this MeCab output.

```text
東京都	名詞,固有名詞,地域,一般,*,*,東京都,トウキョウト,トーキョート
に	助詞,格助詞,一般,*,*,*,に,ニ,ニ
住ん	動詞,自立,*,*,五段・マ行,連用タ接続,住む,スン,スン
で	助詞,接続助詞,*,*,*,*,で,デ,デ
いる	動詞,非自立,*,*,一段,基本形,いる,イル,イル
EOS
```

Each line contains the original token, a tab, and nine comma-separated fields. The first four describe the part of speech. The rest give the conjugation type, conjugation form, base form, reading, and pronunciation. An asterisk (`*`) marks an empty field.

For standard input, hasami trims each line and skips blank lines. Use `-j` to set the thread count (one per CPU by default) or `-j 1` for single-threaded processing. Results stay in input order. Empty input produces no output and exits successfully. The CLI flushes buffered output before waiting for more input, so you can also send one line and read its result at a time.

To export all entries as a 13-column MeCab CSV file, run `hasami export --dict "$(hasami dict path)" --output lex.csv`. Omit `--output` to send the CSV to stdout and the entry count and elapsed time to stderr. Entries are sorted by the bytes of their surface forms. Entries with identical forms retain their dictionary order.

### Rust

Use the name `hasami` for the `hasami-nlp` package from crates.io.

```toml
[dependencies]
# Analyzer, Dictionary, Token, and sentence, with only memmap2 and bytemuck as dependencies
hasami = { package = "hasami-nlp", version = "26", default-features = false, features = ["analyzer"] }
```

The Cargo dependency supplies the library. Install the CLI separately using the [installation instructions](#installation) and run `hasami dict download` to get `ipadic-neologd-sudachi.hsd`.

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

Enable the `download` feature to fetch dictionaries directly from your application with `hasami::download`. The [Rust API guide](docs/rust-api.md) covers feature selection, version pinning, downloading and embedding dictionaries, sentence splitting, part-of-speech normalization, and concurrent analysis.

### Python and C

Install the PyPI package for CPython 3.9 or later, then download the dictionary with the same Python interpreter. The package includes the dictionary commands.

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

The [Python API guide](docs/python-api.md) covers installation and the public classes. The [C API guide](docs/c-api.md) describes the functions and includes a working example.

### RubyGems

The CLI gem supports Linux (glibc on x86_64 and ARM64), macOS (Apple Silicon), and Windows (x64 RubyInstaller with UCRT). For musl, use the CLI archive from GitHub Releases. Run `hasami dict download` to get the dictionary.

## Dictionaries

[GitHub Releases](https://github.com/owayo/hasami/releases/latest) provides three dictionaries. The table shows [sample uncompressed sizes](docs/benchmark.md#dictionaries-used-in-the-comparison) in decimal MB (1 MB = 1,000,000 bytes).

| Dictionary | Contents | Size | Recommended use |
| --- | --- | ---: | --- |
| `ipadic` | IPAdic with hasami corrections and additions | 15.7 MB | Small footprint and basic analysis |
| `ipadic-neologd` | Corrected IPAdic + NEologd | 196.6 MB | New words and proper nouns |
| `ipadic-neologd-sudachi` | Corrected IPAdic + NEologd + SudachiDict | 210.8 MB | **Recommended** for the largest vocabulary |

The distributed dictionaries include corrections to vocabulary, readings, pronunciations, part-of-speech tags, and word boundaries.

| Correction | Details |
| --- | --- |
| Vocabulary | additional entries cover technical, business, scientific, and everyday vocabulary and abbreviations. Words such as 「深掘り」 and 「腹落ち」 have their own entries to keep them together. |
| Readings and pronunciations | hasami corrects or removes entries that cause misreadings and restores long vowels missing from SudachiDict readings. |
| Part-of-speech tags | common nouns such as 「成果物」 and 「可視化」 can be misclassified as proper names. hasami corrects the tags and replaces individual entries such as 「ユースケース」 when needed. |
| Word boundaries and units | hasami removes entries that treat a phrase or sentence as one noun or a quantity and its unit as a proper name. It also adjusts unknown symbols and gives units such as `%`, `℃`, and `㎏` readings and counter tags. |

`ipadic` includes corrections for symbols and unknown words, entries for units and half-width digits, and removals of foreign names that cause misreadings. `ipadic-neologd` and `ipadic-neologd-sudachi` add the extra vocabulary and the full set of repairs. The source CSV files for additions and removals are private. The resulting dictionaries are available in public releases.

- [Dictionary guide](docs/dictionaries.md) covers download options, storage, local builds, the `.hsd` format, and dictionary licenses.
- [Dictionary repair](docs/dictionary-repair.md) explains how `hasami repair` handles phrases, quantities, common nouns tagged as proper nouns, and foreign names.

[How the analyzer works](docs/architecture.md) traces the steps from dictionary lookup to token output and explains whitespace and unknown words.

## Benchmarks

We analyzed 482 lines (265,281 bytes) of Natsume Sōseki’s *Botchan* on one thread on an Apple M2 (24 GiB, macOS 27.3.1). The table shows median times for a full pass after warm-up. The Python timings include creating token objects, reading attributes, and computing a verification value.

| Dictionary | Rust | Python |
| --- | ---: | ---: |
| `ipadic` | 20.866 ms | 291.193 ms |
| `ipadic-neologd` | 24.383 ms | 273.559 ms |
| `ipadic-neologd-sudachi` | 26.131 ms | 246.944 ms |

System load varied during the measurements. The [comparison with MeCab and Sudachi](docs/benchmark.md) includes variability, time to first result, peak memory, and regression tests for word boundaries and readings. See the [test conditions, raw data, and recalculation instructions](docs/measurements/analyzer-comparison-20261226/README.md) for details.

### Dictionary tools

On Windows, extracting 18,761 sentence-splitting exceptions from the recommended dictionary took 0.64 seconds, down from 3.57 seconds (medians of five runs each). Peak memory fell from 502 MiB to 143 MiB. See the [results for all three dictionaries](docs/measurements/sentence-exceptions-20261128/README.md).

See the [development guide](docs/development.md) for build, test, and dictionary creation instructions.

## License

<!-- standard:license:start -->
[MIT](LICENSE) AND [NAIST-2003](THIRD_PARTY_LICENSES.md) AND [Apache-2.0](LICENSE-APACHE-2.0) AND [BSD-3-Clause](THIRD_PARTY_LICENSES.md)
<!-- standard:license:end -->

The source code is available under the MIT license. The embedded sentence-splitting exceptions (`src/sentence/builtin_exceptions.txt`) come from the surface forms in mecab-ipadic (NAIST-2003), mecab-ipadic-NEologd (Apache-2.0), and SudachiDict (Apache-2.0, including UniDic under BSD-3-Clause). Binaries linked with hasami include the exception table even when distributed without a dictionary. Include the notices from [`src/sentence/builtin_exceptions.NOTICE`](src/sentence/builtin_exceptions.NOTICE) when redistributing them. See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for details.

The distributed dictionaries use IPAdic (NAIST-2003), mecab-ipadic-NEologd (Apache-2.0), and SudachiDict (Apache-2.0). When redistributing a dictionary, include `THIRD_PARTY_LICENSES-<version>.md` from the release. The [dictionary guide](docs/dictionaries.md#dictionary-licenses) lists the copyright notices for each dictionary.
