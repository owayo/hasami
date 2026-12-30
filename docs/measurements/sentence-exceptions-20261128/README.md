# Time and memory for extracting sentence exceptions

[日本語](README.ja.md) | English

Only 18,761 of the recommended dictionary’s 4,668,048 surface forms appear in `export-sentence-exceptions` output. The original implementation copied all forms, sorted them by bytes and folded character widths. The new traversal copies only forms containing sentence-ending punctuation, applies the same width folding, removes duplicates, and sorts the result.

| Dictionary | Median elapsed time, before → after | Reduction | Median CPU time | Median peak working set |
| --- | ---: | ---: | ---: | ---: |
| IPAdic | 365 → 122 ms | 66.7% | 188 → 47 ms | 33.3 → 13.3 MiB |
| IPAdic + NEologd | 3,790 → 829 ms | 78.1% | 2,563 → 625 ms | 468.4 → 134.4 MiB |
| IPAdic + NEologd + SudachiDict (recommended) | 3,572 → 644 ms | 82.0% | 2,813 → 578 ms | 502.0 → 142.8 MiB |

Both builds used `cargo build --release --locked` with Rust 1.98.1 on Windows 11 (Ryzen 7 5700X). The baseline was `4e23f06`. The new extractor used the same dependencies. Inputs came from v26.11.106. The parent and CLI processes ran on logical CPU 8. After one warm-up per version and dictionary, the test alternated the order of the two versions for five measurements each.

Elapsed time includes startup and writing the file. Other checks ran during the first part of the experiment. Times for the recommended dictionary ranged from 2.151 to 4.555 seconds before the change and 0.573 to 0.967 seconds after it. See [all 30 samples](measurements.jsonl).

For each dictionary the output SHA-256 matched across versions, including the warm-ups. With the same relative dictionary path, the generated table matched the checked-in file byte for byte, including its header (615,056 bytes, SHA-256 `0057bdaa5bfa55eb707631352abfbeaa9bb98b604f797b742698eef1e7219cbe`).

To repeat the comparison, supply the two release builds and matching copies of the same dictionaries.

```bash
mise exec -- python scripts/bench-dictionary-tooling.py \
  --before path/to/before/hasami --after path/to/after/hasami \
  --dict dict/ipadic.hsd --dict dict/ipadic-neologd.hsd --dict dict/ipadic-neologd-sudachi.hsd \
  --job exceptions --rounds 5 --output measurements.jsonl
```
