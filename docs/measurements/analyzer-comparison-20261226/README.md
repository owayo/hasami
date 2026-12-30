# Morphological analyzer comparison, 2026-12-26

[日本語](README.ja.md) | English

The [API comparison](../../benchmark.md#api-and-startup-costs-on-2026-12-26) uses medians. Each pass covers all 482 lines of *Botchan*. The [Windows run](../../benchmark.md#api-comparison-on-2026-10-27) used different hardware and versions.

## Environment

Apple M2 (eight cores), 24 GiB, macOS 27.3.1 arm64, Rust 1.99.0, Python 3.14.8, Temurin 27+35, hyperfine 2.0.0. One unpinned thread called each analyzer. Verification warmed the OS page cache. Cold-cache performance was not measured.

**System load varied.** All passes, including unusually slow ones, count toward the results. Small differences between medians do not establish a reliable ranking.

| Configuration | Implementation | Dictionary |
| --- | --- | --- |
| hasami / hasami-python | Rust and official PyO3 bindings from [975bbe2](https://github.com/owayo/hasami/commit/975bbe208a14fd76ff1ec1ae0ed4e7ea97d11647) | [v26.12.104](https://github.com/owayo/hasami/releases/tag/v26.12.104), HSD v6. The labels ipadic, neologd and merged denote ipadic, ipadic-neologd and ipadic-neologd-sudachi. |
| mecab / mecab-python | [MeCab](https://taku910.github.io/mecab/) 0.996 C API and [mecab-python3](https://pypi.org/project/mecab-python3/1.0.12/) 1.0.12 | IPAdic 2.7.0-20070801 (UTF-8) |
| sudachi-java-A | [Sudachi](https://github.com/WorksApplications/Sudachi) 0.8.2, `-Xms256m -Xmx1g` | [SudachiDict core 20261015](https://pypi.org/project/SudachiDict-core/20261015/), V1, mode A |
| sudachi-rs-A / sudachi-python-A | [sudachi.rs](https://github.com/WorksApplications/sudachi.rs) 0.7.0 and [SudachiPy](https://pypi.org/project/SudachiPy/0.7.0/) 0.7.0 | Same file and mode as Java |

The hasami build identified itself as 26.12.104 and predates the subsequent maintenance changes. Its [corrected IPAdic](../../../README.en.md#dictionaries) differs from MeCab’s. Vocabulary, segmentation and output fields all affect the results.

## Input and checks

The input is Natsume Sōseki’s [*Botchan*](https://www.aozora.gr.jp/cards/000148/card752.html) from Aozora Bunko, converted from Shift_JIS to UTF-8. Ruby annotations and editorial notes were removed, chapter headings and dates retained, and each nonempty paragraph placed on its own line. The 265,281 bytes follow the earlier [source, terms and conversion process](../analyzer-comparison-20261004-main/corpus-manifest.json). See [manifest.json](manifest.json) for input and dictionary SHA-256 values.

Each line excludes its newline and starts at UTF-8 byte zero. End positions are exclusive. Checks exclude empty and whitespace-only tokens, verify surface text and reject overlaps and missing non-whitespace characters. Each pass computes FNV-1a 64 over each surface form, a `0xff` delimiter and the start and end offsets as eight-byte little-endian integers.

For all five native and Python pairs sharing a dictionary, surfaces, start and end offsets, tags, readings and lemmas matched on every line. SudachiPy was compared with sudachi.rs. See `binding_output_comparisons` in the manifest.

## Time and memory

- Six rounds used a fresh process per configuration. Each round shifted the starting position and every other round reversed the order. Load timing starts after runtime initialization and imports. Time to first result also includes consuming the first line. Both metrics have six samples. Loading does not force all mapped pages into memory.
- After the first result, each process ran five warm-up passes and ten timed passes. Each configuration has 60 full-pass samples. The interquartile range (IQR) is the third quartile minus the first. Timing includes analysis, surface and offset access and verification. Input I/O and JSON output fall outside this interval. Python timing includes object creation, attribute access, UTF-8 conversion and verification. Java JIT compilation and garbage collection remained enabled.
- Peak RSS covers the entire API process, including the runtime and dictionary pages touched. Each round yielded one sample.
- [hyperfine](https://github.com/sharkdp/hyperfine) ran the common harness with `--shell=none --warmup 2 --runs 10`. This measures startup, input, loading, the first line, one full pass, result JSON and process exit. The harness calls the APIs directly. CPU time covers the same interval and may exceed elapsed time when helper threads run concurrently.

## Regression checks

[accuracy.json](accuracy.json) records the [six-sentence fixture](../analyzer-comparison-20261004-main/regression-fixture.jsonl). Boundaries exclude the last token end on each line. Span scores require matching both offsets. Tags use shared coarse categories. For each attribute, the score counts matches on correct spans divided by the annotation count, including omissions. Only 19 non-punctuation tokens have reading and lemma annotations. The fixture has no human review and *Botchan* has no gold annotations here. These tests do not measure general accuracy.

## Recalculate the table

From the repository root, run this standard-library script. It reads [all API samples](api.jsonl) and [hyperfine results](cli.json), checking for missing or duplicate passes, line and byte counts, token counts, checksums, exit codes and time units. No new benchmark run or dictionary download is needed.

```bash
mise exec -- python docs/measurements/analyzer-comparison-20261226/summary.py
```

| Configuration | Load ms | First result ms | Full pass ms | IQR ms | RSS MiB | With startup ms | CPU for same interval ms | Tokens |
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
