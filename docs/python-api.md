# Using hasami from Python

[日本語](python-api.ja.md) | English

The PyO3 bindings live in `hasami-python/`. Install the `hasami-nlp` distribution and import `hasami`.

## Installation

Use CPython 3.9 or newer. Wheels are available for Linux with glibc on x86_64 and ARM64, macOS on Apple Silicon, and Windows x64.

Before the first analysis, download a [dictionary](dictionaries.md) with the same interpreter. The wheel ships without the `.hsd` file.

```bash
python -m pip install hasami-nlp
python -m hasami dict download
python -m hasami dict path
```

`python -m hasami dict` accepts the same arguments as `hasami dict`. The wheel provides all you need to run it. Use `python -m hasami dict list` to check installed dictionaries. Offline, use `python -m hasami dict install ipadic.hsd.zst` to check and install a local copy.

### Building from source

`mise.toml` pins maturin and Python. Activate a virtual environment before running `maturin develop`.

```bash
cd hasami-python
mise install
mise exec -- python -m venv .venv
source .venv/bin/activate
mise exec -- maturin develop --release
```

## First analysis

```python
import hasami

analyzer = hasami.Analyzer()

tokens = analyzer.tokenize("東京都に住んでいる")
for token in tokens:
    print(f"{token.surface}\t{token.pos}")
```

`hasami.Analyzer()` first checks `HASAMI_DICT`, then the [dictionary directory](dictionaries.md#distributed-dictionaries). Set `HASAMI_DATA_DIR` to change both the download and search locations. To open a particular file, pass a path such as `hasami.Analyzer("dict/ipadic.hsd")`. When no default dictionary is available, the constructor raises `FileNotFoundError`. Analysis never initiates a download.

## Merge CSV entries into a dictionary

```python
builder = hasami.DictBuilder()
builder.load_hsd("dict/ipadic.hsd")
builder.add_csv_dir("./extra/")
builder.build("merged.hsd")
```

## Space-separated tokens

```python
print(analyzer.wakachi("東京都に住んでいる"))
# => 東京都 に 住ん で いる
```

## Analyze text concurrently

Tokenization releases the GIL. Use `clone_for_worker()` to share the dictionary without copying it while giving each worker its own workspace. Call `prewarm()` before dispatching work to read the dictionary pages used by the analyzer.

```python
import hasami
from concurrent.futures import ThreadPoolExecutor

analyzer = hasami.Analyzer()
analyzer.prewarm()

def tokenize_one(args):
    worker, text = args
    return [t.surface for t in worker.tokenize(text)]

texts = ["文1", "文2", "文3", "文4"]
workers = [analyzer.clone_for_worker() for _ in texts]

with ThreadPoolExecutor(max_workers=4) as ex:
    results = list(ex.map(tokenize_one, zip(workers, texts)))
```

## Token attributes

```python
token = analyzer.tokenize("猫")[0]
token.surface        # Original text, "猫"
token.pos            # Part of speech, "名詞,一般,*,*"
token.conj_type      # Conjugation type, "" for unknown or uninflected words
token.conj_form      # Conjugation form, e.g. "連用形" for a verb
token.base_form      # Lemma, "猫"
token.reading        # "ネコ"
token.pronunciation  # "ネコ"
token.start          # First UTF-8 byte, 0
token.end            # Exclusive end, 3
token.word_cost      # Dictionary cost, e.g. 3987
token.is_known       # True for a dictionary entry
token.coarse_pos     # Normalized Rust CoarsePos name, "Noun"
token.is_negation    # False
token.mora_count     # 2
```

Invalid dictionary references during analysis raise `ValueError`. Opening a dictionary that cannot be read raises `IOError`.
