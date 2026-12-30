# Dictionaries

[日本語](dictionaries.ja.md) | English

hasami reads `.hsd` files. This guide covers installation, source builds, the binary format and redistribution. See [dictionary repair](dictionary-repair.md) for correcting individual entries.

## Distributed dictionaries

The three built dictionaries are release assets. These example sizes come from a local HSD v6 rebuild and use decimal MB. A v6 reader rejects v5 and earlier files.

| Dictionary | Contents | Size | Use |
| --- | --- | ---: | --- |
| `ipadic` | IPAdic | 15.7 MB | Basic analysis |
| `ipadic-neologd` | IPAdic + NEologd | 197.3 MB | New words and names |
| `ipadic-neologd-sudachi` | IPAdic + NEologd + SudachiDict | 210.9 MB | Recommended, largest vocabulary |

The crates.io and PyPI packages require a separate dictionary. Use the release matching the installed version because formats and repairs can change. All `hasami dict` commands also work as `python -m hasami dict`.

```bash
hasami dict download
hasami dict download ipadic
hasami dict download --all
hasami dict download --tag v26.12.102
hasami dict download --base-url https://mirror.example.com/hasami/v26.12.102
hasami dict list
hasami dict list --remote
hasami dict path
hasami dict install ipadic.hsd.zst
```

Downloads prefer zstd (roughly one third of the raw size). The installer checks sizes and SHA-256 for both compressed and expanded files, opens the dictionary, then renames a temporary file in the destination directory. A missing compressed asset (HTTP 404) triggers a notice and a retry with the raw file. Other failures stop the download. Use `--uncompressed` to request raw data directly.

An existing match needs only a catalog check. Replacing a different file requires `--force`. A failed download leaves the original in place. Use `--json` for paths, sizes and hashes or `--quiet` to suppress progress and results. Requests honor `HTTPS_PROXY` and `NO_PROXY` and use the OS certificate store.

For local installation, `dict install` checks a neighboring `dictionaries-<version>.json`, a legacy `dictionaries.json` or an explicit `--catalog`. Without a catalog it verifies the entire dictionary.

To select a file explicitly, use `--dict` on the CLI, `Analyzer::load(path)` in Rust or `hasami.Analyzer(path)` in Python. Without a path, the CLI, `Analyzer::load_default()` and `hasami.Analyzer()` check `HASAMI_DICT` first. If it is unset, they look in the data directory. The first available setting in this list determines that directory.

1. `HASAMI_DATA_DIR`
2. `$XDG_DATA_HOME/hasami/`
3. `%LOCALAPPDATA%\hasami\` on Windows
4. `~/.local/share/hasami/`

Selection prefers `ipadic-neologd-sudachi`, then `ipadic-neologd`, then `ipadic`, then other files in name order. Automatic selection and listing skip dotfiles and filenames outside UTF-8. An explicit path can still select these files.

For a direct download, use the release tag in the URL and the version without its leading `v` in asset names. On macOS, replace `sha256sum --check --strict -` with `shasum -a 256 -c`.

```bash
version=$(hasami --version | awk '{print $2}')
base="https://github.com/owayo/hasami/releases/download/v$version"
file="ipadic-neologd-sudachi-$version.hsd"
curl -fL --remote-name-all "$base/$file" "$base/SHA256SUMS-$version.txt"
awk -v file="$file" '$2 == file' "SHA256SUMS-$version.txt" | sha256sum --check --strict -   # On macOS use shasum -a 256 -c
hasami dict install "$file"
```

Official dictionaries install as `<name>.hsd`. If the versioned catalog returns HTTP 404, the downloader tries the legacy filename. Mirrors can use `dictionaries.json` from `dict manifest`.

| Asset | Contents |
| --- | --- |
| `<name>-<version>.hsd` | Dictionary |
| `<name>-<version>.hsd.zst` | Same dictionary, compressed with zstd |
| `dictionaries-<version>.json` | Release, format, recommended dictionary, sizes and SHA-256 values |
| `SHA256SUMS-<version>.txt` | Hashes of release assets |
| `THIRD_PARTY_LICENSES-<version>.md` | Notices to include with redistributed dictionaries |

Release builds run `scripts/build-dict.sh` at the tag. They require full verification, acceptance tests and a comparison with the checked-in sentence exceptions.

## Local builds

Building the distributed dictionaries takes git, curl, xz, unzip and the pinned Python from `mise install`. The extra CSV inputs live in a private repository. With access, fetch the head of the branch in `scripts/dictionary-inputs.json` into the ignored `dict/` directory. Inspect existing files and uncommitted changes before cloning or updating.

```bash
git clone https://github.com/owayo/hasami-dictionaries.git dict
git -C dict switch main
git -C dict pull --ff-only origin main
mise exec -- python3 scripts/dictionary_inputs.py verify --clean
```

Inputs are unnecessary for normal builds. If you lack access, run `make dict-download` to get the public binaries. Missing inputs stop a dictionary build. Local experiments can use edited inputs, while CI requires a clean checkout.

```bash
# All three dictionaries, or one target at a time
make dict
make dict-ipadic
make dict-neologd
make dict-sudachi

# Local only, for written and spoken Japanese respectively
make dict-unidic-cwj
make dict-unidic-csj

# Remove downloaded sources and intermediate products
make dict-clean
```

- `ipadic.hsd` uses `scripts/prepare_ipadic.py`, removes conflicting foreign name parts and adds half-width digits from `dict/user/ascii-numerals.csv` and the selected word 最頻値. It skips pronunciation repair. `scripts/select_dictionary_words.py` preserves all 13 columns from the shared CSV and fails on missing or invalid entries. The price reading of 値 and the entry 頻る remain.
- `ipadic-neologd.hsd` adds NEologd seed data, applies the [repair pipeline](dictionary-repair.md), then merges `dict/user/*.csv`.
- `ipadic-neologd-sudachi.hsd` also merges raw SudachiDict data converted by `scripts/convert_sudachi_raw.py` before the same repairs.

### IPAdic preprocessing

The preparation script leaves upstream files intact. The `ipadic_patch` metadata records the changes.

1. Unknown symbols become single `記号,一般` tokens only where no known word starts. This keeps the punctuation in 楽しみたい——。 out of a single noun.
2. Unknown candidates use MeCab grouping and prefix lengths. Set HIRAGANA to `0 0 2`, ALPHA and NUMERIC to `1 1 1`, and classify `・`, `×` and `÷` as symbols. In 33,000 news lines the proportion of IPAdic tokenizations matching MeCab rose from 64.7% to 88.5%. [Katakana compound handling](architecture.md#unknown-words) brought it to 87.7% by splitting compounds.
3. Seven EUC-JP characters vary by mapping. Use JIS mappings such as —, 〜 and −, plus Windows variants ―, ～ and － as extra surface forms for 33 entries. Both あ〜 and あ～ yield アー.
4. Correct `0x00D0` in SPACE to `0x000D`. Otherwise the letter Ð disappears as whitespace.
5. Add readings for `%`, `‰`, `℃`, `℉`, `°`, `°C`, `°F` and over 170 compatibility units such as ㎏, ㎞, ㌢ and ㍍. They share the tag, context ID and cost of ％.

### SudachiDict coverage

Import content words and symbols while rejecting surface forms present in IPAdic, NEologd or custom data. Map tags to IPAdic and contexts through `left-id.def`. Skip unmappable combinations. The Sudachi dictionary form preserves lemmas such as 誤る for 誤っ and 読み込む for 読み込み. The selection used 20,000 news lines.

| Imported entries | Added words | Lines with changed readings | Time vs. IPAdic + NEologd |
| --- | ---: | ---: | ---: |
| Earlier CSV conversion including invalid IDs | 1.79 million | 49.3% | 1.75–1.9× |
| All tags including duplicates | 1.41 million | 37.8% | 1.22–1.29× |
| Nouns with new surfaces | 240,000 | 5.6% | 1.0× |
| Content words and symbols with new surfaces (selected) | 400,000 | 7.0% | 1.0–1.03× |

Of 60 randomly inspected changes under the selected rule, 48 improved, five worsened and seven were equivalent. Improvements included cafe → カフェ and 加齢 → カレイ.

### Source cache and provenance

`scripts/dictionary-sources.json` pins the upstream Git commits and the Sudachi raw version and ZIP hashes. CI retrieves the current main branch for private inputs and records the actual commit in `user_dictionary` metadata. Changes to private CSVs require no public commit pin.

`scripts/dictionary_source_cache.sh` reuses a clean, matching checkout in `.dict-src/` without network access. Modified, deleted, staged, untracked or ignored files stop the update. Only standalone checkouts with a normal `.git` directory qualify. Links, linked worktrees, separate common directories, nested directories without their own repository and non-repositories are left alone.

Required tracked inputs under `mecab-ipadic` or `seed` must exist as regular files. The check rejects assume-unchanged and required skip-worktree files. Sparse exclusions outside the inputs are allowed. Git status and file presence cannot establish byte identity under arbitrary filters.

Updating a clean cache saves the previous HEAD under `refs/hasami/source-cache/<previous-SHA>`, fetches the pinned commit when needed, and checks it out detached. Local branches and origin remain unchanged. Inspect a failed cache or supply a separate `--src`. Failed first downloads are left in place.

Intermediate files normally disappear at exit. Use `scripts/build-dict.sh --keep-intermediate` to retain `.dict-src/build/*.base.hsd` for repair experiments. One cached rebuild took about five minutes, including three minutes for Sudachi conversion, at about 3 GB peak RSS.

### Upstream updates

**Update Dictionary Sources** runs at 11:23 JST daily and at release startup. It resolves both Git heads and the latest raw Sudachi version with small and core ZIPs. It recomputes both hashes to catch replacements. Python-only releases such as 20260723.1 do not determine the raw version.

When inputs change, the workflow builds and verifies all three dictionaries, runs acceptance tests, regenerates exceptions and checks ordinary CI before committing only the source JSON and exception file to the default branch. An unchanged result, failed check or push conflict produces no update. The bot push does not start normal CI. Daily updates do not publish releases. Release tags the checked revision after bumping the version.

```bash
# Request validation only, with artifacts but no push
gh workflow run dict-update.yml -f dry_run=true

# Update the local record and rebuild without committing
mise exec -- python3 scripts/dictionary_sources.py update
make dict
```

For dictionary pull requests, run **Build Dictionaries** on the branch. The workflow builds, verifies, runs acceptance tests, checks exceptions, compresses and creates a catalog. A read-only deploy key is available only to dictionary workflows. Ordinary CI and fork pull requests do not receive private inputs or keys. Keep CSVs and Git state out of artifacts, releases and source packages.

```bash
gh workflow run dict-build.yml --ref <branch>
gh run download <run-id> -n dictionaries -D /tmp/dicts
```

In `dict/user/*.csv`, lines starting with `#` can be comments. A complete 13-field record starting with `#` is still an entry, allowing hashtags.

## Manual builds

```bash
# Build from a directory of MeCab CSV files
hasami build --input ./ipadic/ --output dict.hsd

# Merge CSV entries into an existing dictionary
hasami merge --dict dict.hsd --input custom_words.csv
hasami merge --dict dict.hsd --input ./extra_dict/ --output merged.hsd

# Record the dictionary name, tag set and upstream version
hasami build --input ./unidic/ --output unidic.hsd --meta pos_scheme=unidic --meta sources=unidic-cwj@202512

# Inspect and verify the dictionary, then export MeCab CSV with inflections
hasami info --dict dict.hsd --verify
hasami export --dict dict.hsd --output lex.csv
```

Use separate outputs for `export`, `export-sentence-exceptions` and `dict manifest`. Links back to inputs are rejected, including links to compressed assets for the catalog. Give each dictionary, installed file and compressed file a unique name. Also use distinct input and output directories with `scripts/convert-unidic-csv.py` to avoid overwriting an input CSV.

## HSD format

HSD v6 uses a 64-byte header, a section table and 64-byte-aligned sections. Memory mapping allows a roughly 1 ms load that checks the header and small tables. Only accessed pages need to be read. [Embedded dictionaries](rust-api.md#embed-a-dictionary) can use `Dictionary::from_static` without a copy.

Surface forms use a character-based double-array trie with compressed tails. Ordinary entries need four bytes if every left context equals its right context, otherwise six. Grammar records share tags and inflection data. Deduplicated feature records reference this grammar and store readings, pronunciations and lemmas. Only selected tokens need decoding.

`hasami info` shows names, tag sets, upstream versions and repairs. Use `hasami info --verify` for complete validation and `try_tokenize` for fallible analysis. Rebuild incompatible files with `scripts/build-dict.sh` or `hasami build`. Writers create temporary files exclusively and rename them into place. Never overwrite a mapped dictionary in place.

`--prune-dominated` keeps the cheapest candidate per identical surface, left and right contexts and full features. Ties retain the earliest entry. Alternatives needed by contextual reading rules remain available. Pruned output preserves the best path but cannot serve as input to merge or repair. Distributed dictionaries are unpruned.

See [experiments and measurements](hsd-format.md), [v6 changes](hsd-v6.md) and [shared grammar in v5](hsd-v5.md).

## Dictionary licenses

Redistribute `THIRD_PARTY_LICENSES-<version>.md` from the release with the dictionaries. See the [full notices](../THIRD_PARTY_LICENSES.md).

### IPAdic

The base is [MeCab IPAdic](https://taku910.github.io/mecab/#download) 2.7.0-20070801. See also [NAIST-jdic](https://ja.osdn.net/projects/naist-jdic/).

> Copyright 2000, 2001, 2002, 2003 Nara Institute of Science and Technology. All Rights Reserved.
>
> Use, reproduction, and distribution of this software is permitted. Any copy of this software, whether in its original form or modified, must include both the above copyright notice and the following paragraphs.
>
> Nara Institute of Science and Technology (NAIST), the copyright holders, disclaims all warranties with regard to this software, including all implied warranties of merchantability and fitness, in no event shall NAIST be liable for any special, indirect or consequential damages or any damages whatsoever resulting from loss of use, data or profits, whether in an action of contract, negligence or other tortuous action, arising out of or in connection with the use or performance of this software.
>
> A large portion of the dictionary entries originate from ICOT Free Software. The following conditions for ICOT Free Software apply to the current dictionary as well.
>
> Each User may also freely distribute the Program, whether in its original form or modified, to any third party or parties, PROVIDED that the provisions of Section 3 ("NO WARRANTY") will ALWAYS appear on, or be attached to, the Program, which is distributed substantially in the same form as set out herein and that such intended distribution, if actually made, will neither violate or otherwise contravene any of the laws and regulations of the countries having jurisdiction over the User or the intended distribution itself.

### mecab-ipadic-NEologd

The NEologd dictionaries merge [seed data](https://github.com/neologd/mecab-ipadic-neologd) with IPAdic. The IPAdic terms also apply.

> Copyright 2015-2019 Toshinori Sato (@overlast)
>
> Licensed under the Apache License, Version 2.0 (the "License");
> you may not use this file except in compliance with the License.
> You may obtain a copy of the License at
>
>     http://www.apache.org/licenses/LICENSE-2.0
>
> Unless required by applicable law or agreed to in writing, software
> distributed under the License is distributed on an "AS IS" BASIS,
> WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
> See the License for the specific language governing permissions and
> limitations under the License.

### SudachiDict

The combined dictionary converts [SudachiDict](https://github.com/WorksApplications/SudachiDict) small and core raw vocabulary to IPAdic tags and contexts. It contains data from UniDic (BSD 3-Clause) and NEologd (Apache 2.0).

> Copyright (c) 2017-2023 Works Applications Co., Ltd.
>
> Licensed under the Apache License, Version 2.0

### UniDic

Local builds use [UniDic](https://clrd.ninjal.ac.jp/unidic/) CWJ and CSJ 202512. The written and spoken dictionaries are not bundled. See the [download page](https://clrd.ninjal.ac.jp/unidic/download.html) for the available licenses.

> Copyright (c) 2011-2021, The UniDic Consortium
>
> All rights reserved.
>
> UniDic is released under any of the following licenses:
> - GNU General Public License (GPL), version 2.0 or later
> - GNU Lesser General Public License (LGPL), version 2.1 or later
> - BSD License (3-clause)
>
> You may choose any of the above licenses.
