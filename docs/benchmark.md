# Benchmarks

[日本語](benchmark.ja.md) | English

## API and startup costs on 2026-12-26

On an Apple M2 with 24 GiB running macOS 27.3.1, one thread analyzed the 482 lines (265,281 bytes) of Natsume Sōseki’s *Botchan*. With the recommended dictionary the median full pass took **26.131 ms** in Rust and **246.944 ms** in Python.

The test compared [hasami at 975bbe2](https://github.com/owayo/hasami/commit/975bbe208a14fd76ff1ec1ae0ed4e7ea97d11647) with the v26.12.104 dictionaries, MeCab 0.996 with IPAdic 2.7.0, and Sudachi Java 0.8.2 and Rust 0.7.0 with SudachiDict core 20261015 in mode A. Vocabulary and segmentation differ.

All times and peak RSS are medians. Verification warmed the OS cache. First result includes loading and the first line. Full pass covers one traversal after warm-up. RSS covers the entire process. The last column includes startup, the initial analysis, one full pass and process exit. **System load varied.** IQR measures the spread of the middle half of the 60 pass times. Startup tests ran separately, so their medians can be lower than those for the traversal alone.

### Native APIs

| Engine / dictionary | Load ms | First result ms | Full pass ms | IQR ms | Peak RSS MiB | With startup ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| hasami / ipadic | 0.259 | 0.306 | 20.866 | 8.427 | 19.1 | 28.920 |
| hasami / ipadic-neologd | 0.248 | 0.302 | 24.383 | 14.477 | 81.0 | 33.452 |
| hasami / recommended dictionary | 0.276 | 0.331 | 26.131 | 10.012 | 89.5 | 38.577 |
| MeCab / IPAdic | 0.953 | 0.967 | 14.806 | 23.448 | 24.4 | 38.651 |
| Sudachi Java / core A | 162.339 | 178.259 | 256.837 | 213.694 | 336.5 | 832.383 |
| sudachi.rs / core A | 35.850 | 35.903 | 64.874 | 19.251 | 146.4 | 97.982 |

### Python APIs

Python 3.14.8 ran the official PyO3 bindings, mecab-python3 1.0.12 and SudachiPy 0.7.0. Full-pass timings include creating tokens, reading attributes and computing verification values in Python.

| Engine / dictionary | Load ms | First result ms | Full pass ms | IQR ms | Peak RSS MiB | With startup ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| hasami / ipadic | 0.297 | 0.361 | 291.193 | 115.275 | 39.9 | 259.616 |
| hasami / ipadic-neologd | 0.302 | 0.385 | 273.559 | 140.664 | 101.8 | 264.685 |
| hasami / recommended dictionary | 0.280 | 0.345 | 246.944 | 65.956 | 110.1 | 380.744 |
| mecab-python3 / IPAdic | 1.705 | 1.764 | 292.796 | 326.834 | 45.9 | 357.814 |
| SudachiPy / core A | 32.287 | 32.431 | 305.767 | 138.123 | 168.7 | 467.323 |

### Segmentation and reading regression checks

The six separate test sentences have no human annotation review. Results do not measure accuracy on general text.

| Implementation | Span F1 | Part of speech | Reading | Lemma |
| --- | ---: | ---: | ---: | ---: |
| hasami (three dictionaries), MeCab and their Python bindings | 1.00 | 25/25 | 19/19 | 19/19 |
| Sudachi Java, sudachi.rs and SudachiPy | 1.00 | 25/25 | 17/19 | 19/19 |

Both differing readings are valid alternatives. The fixture expects ワタシ for 私 and アシタ for 明日. Sudachi returned ワタクシ and アス. See [test conditions, all samples and the recalculation script](measurements/analyzer-comparison-20261226/README.md).

### Dictionaries used in the comparison

Uncompressed sizes in [v26.12.104](https://github.com/owayo/hasami/releases/tag/v26.12.104) use decimal MB (1,000,000 bytes).

| Dictionary | Contents | Size | Typical use |
| --- | --- | ---: | --- |
| `ipadic` | Corrected IPAdic | 15.7 MB | Small footprint |
| `ipadic-neologd` | Corrected IPAdic + NEologd | 196.6 MB | New words and names |
| `ipadic-neologd-sudachi` | Corrected IPAdic + NEologd + SudachiDict | 210.8 MB | Recommended, largest vocabulary |

## API comparison on 2026-10-27

This Windows run used different hardware and dictionaries. It cannot isolate the effect of the version change. The same 482 lines ran on a Ryzen 7 5700X (8 cores, 16 threads), 32 GiB RAM and Windows 11 10.0.26300 x64. Tools were Rust 1.99.1, Python 3.14.10, Temurin Java 27+35, uv 0.13.5, Gradle 9.8.2 and hyperfine 2.0.0. All Python runs used 3.14 because mecab-python3 1.0.12 failed to build with 3.15.

| Implementation | Version | Dictionary |
| --- | --- | --- |
| hasami Rust and official PyO3 | 26.10.107, [2ef769e](https://github.com/owayo/hasami/commit/2ef769ea807669652e2b36fc7189bc104f74789a) | All three [v26.10.107 dictionaries](https://github.com/owayo/hasami/releases/tag/v26.10.107), HSD v5. Sizes, SHA-256 and full validation passed. |
| MeCab C and mecab-python3 | 0.996 and 1.0.12 using the same bundled DLL | IPAdic 2.7.0-20070801, the precompiled UTF-8 dictionary from ipadic 1.0.0 |
| Sudachi Java | 0.8.2 | SudachiDict 20260723.1 core V1, mode A |
| sudachi.rs and SudachiPy | 0.7.0 | Same file and mode as Java |

Dictionary labels identify the upstream sources. The [hasami dictionaries](../README.en.md#dictionaries) also include symbol, unit and half-width digit corrections. Both NEologd variants add vocabulary and repairs to readings, pronunciations, tags and segmentation.

Six rounds varied the order and used fresh processes with ten warm-up and ten measured passes each. Full-pass medians use 60 observations per configuration (660 total). Loading and first result each have six samples. The API interval covers analysis, surfaces, UTF-8 offsets and checksums. Input and JSON formatting are separate. One calling thread had normal priority and access to all 16 logical CPUs. Java used `-Xms256m -Xmx1g` with GC and JIT threads enabled.

IQR spans the middle 50% of results. The coefficient of variation (CV) divides standard deviation by the mean and includes outliers. A CV of 0.03 means the standard deviation is about 3% of the mean.

### Native API results

| Engine / dictionary | Load ms | First result ms | Full pass ms | IQR ms | CV |
| --- | ---: | ---: | ---: | ---: | ---: |
| hasami / IPAdic | 0.226 | 0.298 | 20.931 | 0.785 | 0.04 |
| hasami / IPAdic + NEologd | 0.221 | 0.316 | 23.385 | 0.832 | 0.03 |
| hasami / IPAdic + NEologd + SudachiDict | 0.217 | 0.288 | 22.742 | 1.152 | 0.04 |
| MeCab C / IPAdic | 0.476 | 0.507 | 14.912 | 0.579 | 0.04 |
| Sudachi Java / core A | 97.438 | 105.151 | 93.515 | 4.202 | 0.15 |
| sudachi.rs / core A | 35.069 | 35.137 | 68.236 | 2.119 | 0.04 |

### Python API results

Python timing includes calls, token allocation and access, UTF-8 conversion and the checksum loop. Import time precedes loading.

| Engine / dictionary | Load ms | First result ms | Full pass ms | IQR ms | CV |
| --- | ---: | ---: | ---: | ---: | ---: |
| hasami Python / IPAdic | 0.196 | 0.274 | 218.928 | 3.965 | 0.01 |
| hasami Python / IPAdic + NEologd | 0.215 | 0.296 | 222.373 | 8.276 | 0.02 |
| hasami Python / IPAdic + NEologd + SudachiDict | 0.225 | 0.321 | 220.887 | 6.567 | 0.02 |
| mecab-python3 / IPAdic | 2.208 | 2.257 | 206.911 | 6.304 | 0.04 |
| SudachiPy / core A | 48.456 | 48.593 | 266.036 | 5.384 | 0.01 |

### Process time and peak memory

The median from hyperfine covers startup through JSON output, with two warm-ups and ten measurements. The median peak working set covers six whole processes, including warm-up and all iterations. Windows working set and macOS or Linux RSS are different metrics.

| Engine / dictionary | Process ms | IQR ms | Peak working set MiB |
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

Checks covered all 5,302 lines across 11 configurations, including surfaces, UTF-8 positions, character coverage, counts and checksums. Five native and Python pairs also matched on every surface, position, tag, reading and lemma. Caches were warm. Median system-wide CPU utilization was 8.9% (range 6.7–21.9%). No outliers were removed. The Java API had a CV of 0.15. Vocabulary and segmentation differences prevent ranking the engines independently of their dictionaries.

On the six-sentence, 25-token fixture, boundary and span F1, tags and lemmas reached 100% across configurations. Readings matched 100% for hasami and MeCab and 89.5% for Sudachi. Reading and lemma scores used 19 tokens excluding punctuation. The corpus had no accuracy evaluation.

## API comparison on 2026-10-04

The warm-cache API harness compared hasami v26.9.107, MeCab 0.996, mecab-python3 1.0.12, Sudachi Java 0.8.2, sudachi.rs and SudachiPy 0.7.0 on *Botchan*. See the [hashes, samples, hyperfine and RSS](measurements/analyzer-comparison-20261004/README.md), [macOS rerun on main](measurements/analyzer-comparison-20261004-main/README.md), and [Windows release comparison](measurements/analyzer-comparison-20261005-windows/README.md). The CLI figures below cover a different interval.

## Using hasami bench

```bash
# Repeat one sentence
hasami bench --dict dict/ipadic-neologd.hsd --text "東京都に住んでいる人々が増えている。" --iterations 100000

# Take the fastest of three full passes over one sentence per line
hasami bench --dict dict/ipadic-neologd.hsd --file corpus.txt
```

The historical results below used 132,876 lines (24.3 MB) of the livedoor news corpus on an Apple M2 with four performance cores and four efficiency cores. The date and hasami version were not recorded.

## Historical single-threaded library results

`Analyzer::try_tokenize` ran once per line, like `hasami bench --file`, without output formatting.

| Dictionary | Time | Throughput |
|------|-----:|-----:|
| ipadic | 1.00s | 24 MB/s |
| ipadic-neologd | 1.29s | 19 MB/s |
| ipadic-neologd-sudachi | 1.34s | 18 MB/s |

## Historical CLI results from standard input to MeCab format

| Command | ipadic | ipadic-neologd-sudachi |
|---|---:|---:|
| MeCab 0.996 (`mecab -b 1000000`) | 3.09s | — |
| hasami (`-j 1`) | 1.24s | 1.62s |
| hasami (default thread count) | 0.43s | 0.49s |

These measurements precede PR #14. Generating all `unk.def` templates increased CPU time by about 15% for IPAdic and the recommended dictionary in alternating runs. Earlier, the katakana compound rule in PR #10 reduced unknown candidates and sped up the recommended dictionary by about 8%, with no change for IPAdic.

All three memory-mapped dictionaries loaded in under 1 ms. Loading checks the header and small tables. See the [performance notes](performance.md) for methods, experiments and rejected alternatives.
