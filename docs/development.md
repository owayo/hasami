# Development

[日本語](development.ja.md) | English

The Makefile runs tools through `mise exec --`, so the versions in `mise.toml` take effect without shell activation. See the [decision records](adr/README.md) for design choices and the [security policy](../SECURITY.md) for private reporting.

## Setup

<!-- standard:dev:start -->
Requires [mise](https://mise.jdx.dev/). Tool versions are pinned in `mise.toml`.

```bash
make setup   # Install the toolchain (mise) and dependencies
make ci      # Run the same checks as CI (no changes)
```

| Command | Description |
|---|---|
| `make setup` | Install the toolchain (mise) and dependencies |
| `make build` | Build a debug binary |
| `make release` | Build a release binary |
| `make run` | Run the debug binary (arguments via ARGS="...") |
| `make test` | Run the tests |
| `make lint` | Run clippy with warnings as errors |
| `make fmt` | Format the code (rewrites files) |
| `make fmt-check` | Check the formatting (no changes) |
| `make check` | Run fmt-check and lint (no changes) |
| `make ci` | Run the same checks as CI (no changes) |
| `make install` | Install the release binary to INSTALL_PATH (default /usr/local/bin) |
| `make uninstall` | Remove the binary from INSTALL_PATH |
| `make clean` | Remove build artifacts |

Run `make` to list every target. Releases are published from GitHub Actions (**Actions → Release → Run workflow**).
<!-- standard:dev:end -->

Both crates inherit the minimum Rust version from `[workspace.package]` in the root manifest. Follow the [version policy](adr/0001-rust-version.md) when changing the development toolchain.

Run the following command once per clone. The hook prevents commits containing files over 50 MB or private dictionary inputs.

```bash
make setup-hooks
```

`SYSTEM_TOOLS=1` uses the tools on your PATH, for example `make install SYSTEM_TOOLS=1`. Their versions may differ from CI. Dictionary and UniDic builds also use the system git, curl, xz and unzip. Release compression needs zstd.

## Checks and tests

`make ci` runs `make check` (formatting and Clippy) and `make test`. Both lint and test cover the feature-free library, `analyzer` and `download`. The test workspace excludes hasami-python because PyO3 extension modules cannot link as test binaries on macOS and Linux. Workspace Clippy checks the extension at compile time.

```bash
# Include the Python extension in a workspace build
mise exec -- cargo build --locked --workspace

# After make dict-download, run the dictionary tests without other ignored network tests
mise exec -- cargo test --locked --workspace --exclude hasami-python -- --ignored distributed
```

For `info --verify`, `export` or `export-sentence-exceptions` changes, alternate two release binaries. The script checks reports, CSV and exception output for equality. Use `--job exceptions` for extraction alone. See [exception extraction](measurements/sentence-exceptions-20261128/README.md) and [CSV allocations and CPU time](measurements/dictionary-export-20261223/README.md).

```bash
mise exec -- python scripts/bench-dictionary-tooling.py --before before.exe --after after.exe --dict dict/ipadic.hsd --dict dict/ipadic-neologd-sudachi.hsd --rounds 7 --output tooling.jsonl
```

For `tokenize` and `bench`, pair each CLI with a dictionary it can read. The first pair is the baseline. The default input uses 6,000 lines based on the 20 patterns from issue #119 with varying numbers, repeated 20 times (`--repeat`). Cases include `plain` (no trigger characters), `idle` (triggers without corrections) and `units` (one long line with many units).

```bash
mise exec -- python scripts/bench-tokenize.py --output results --variant before=old/hasami=old/ipadic.hsd --variant after=target/release/hasami=dict/ipadic.hsd
```

The script measures instructions with `/usr/bin/time -l` on macOS, uses `perf stat` on Linux, and measures `QueryProcessCycleTime` on one logical CPU on Windows. It compares space-separated output. Use `src/analyzer/gating_tests.rs` to check all token fields.

## CLI implementation

`src/main.rs` dispatches the commands. Under `src/cli/`, `build.rs` handles builds and merges, `repair.rs` handles repair, `dict.rs` manages released dictionaries, and `write.rs` shares CSV input, metadata and output logic. The CLI modules are outside the public Rust API.

`tokenize.rs` handles I/O, formatting and parallelism. `run` connects standard streams and `process_input` accepts `Read` and `Write`. Tests substitute streams for split reads, interruptions, invalid UTF-8, and read, write or flush failures. Flush before blocking on input, emit only complete lines preceding a corrupt line and preserve input order even with multiple workers.

## Dictionaries

Use `scripts/audit_morphology.py` to compare unknown words, readings, tags and segmentation on identical inputs. Inspect context and side effects before drawing conclusions from unknown-word rates. Keep input names, titles, text and contextual results out of public records and commits. Share aggregates and rationale and write independent examples for tests.

`dict/` is untracked. Ordinary builds and CI need no private CSV files. Download the three release dictionaries or, with access to the private inputs, follow the [local build guide](dictionaries.md#local-builds) to check out the current main branch.

```bash
make dict-download
make dict
```

See the [dictionary guide](dictionaries.md) for per-dictionary targets and the [repair guide](dictionary-repair.md) for `make dict-repair`.

## CI

Pushes to main and pull requests targeting main run CI unless changes are confined to `docs/` and root `README.md` or `README.*.md` files. Manual runs have no path filter.

After Ubuntu Quality runs `make setup` and `make ci`, Build checks all six release targets. These cover x86_64 and ARM64 Linux with GNU and musl, Apple Silicon macOS and x86_64 Windows. The [macOS job](adr/0002-macos-ci.md) runs setup and quality checks on the same runner before building. Windows runs `cargo test` directly. A separate Ubuntu job tests dictionary sources and inputs.

For local Windows checks, use Git for Windows both as the Make shell and for the Python tests. The System32 Bash launcher starts WSL. Keep mise locked so Windows-specific settings do not change entries for other platforms.

```powershell
$env:MISE_LOCKED = '1'
make SHELL=C:/PROGRA~1/Git/bin/sh.exe setup
make SHELL=C:/PROGRA~1/Git/bin/sh.exe ci
$env:PATH = "C:\Program Files\Git\bin;" + $env:PATH
mise exec -- python -m unittest discover -s scripts -p 'test_dictionary_*.py'
```

The shared setup action selects mise releases at least 14 days old. CI uses URLs and SHA-256 values from `mise.lock`. Regenerate all four platforms with the CI version of mise after changing tool versions. Authentication avoids incomplete records caused by GitHub API limits.

```bash
MISE_GITHUB_TOKEN=$(gh auth token) mise lock --platform linux-x64,linux-arm64,macos-arm64,windows-x64
```

Keep lockfile format 1 until the mise version in CI supports format 2 (2026.9.7 or newer).

## Releases

Run **Actions → Release → Run workflow**. Versions follow `yy.m.counter` in Japan time. Each new month starts at 100. A production run builds and checks dictionaries and exception data even when upstream revisions are unchanged. It commits any exception changes before bumping the shared version. Both trial and production runs check every member with `cargo metadata --locked` after updating the manifest and lockfile.

A trial (`dry_run`) displays the diff and stops before committing, tagging, building or publishing. A production run commits the two files with the one-line subject `chore(release): v<version>`. The annotated tag and its message both use `v<version>`. The workflow builds six binaries and the [dictionaries](dictionaries.md) from that tag. The CLI archives are named `hasami-<version>-<target>.tar.gz` or `.zip` on Windows.

### Package publishing

The tag also produces Python wheels and Ruby CLI gems for x86_64 and ARM64 Linux with glibc, Apple Silicon and Windows x64. After checking the GitHub Release files and SHA-256 values, the workflow publishes `hasami-nlp` on PyPI, RubyGems and crates.io. The Rust Git package stays `hasami`. The registry package is staged from Cargo’s normalized archive.

The publisher is `owayo/hasami` with `release.yml`. Restrict the `pypi`, `rubygems` and `crates-io` environments to main. PyPI and RubyGems use Trusted Publishing from the first release. RubyGems needs the numeric owner ID shown in Pending Trusted Publishers. The first crates.io upload uses a token scoped to creating the package. Once a trusted publisher is registered, remove the bootstrap secret and revoke that token.

If publishing fails, rerun the failed jobs. Existing releases are checked against registry contents. If the workflow itself needs a fix after tagging, land the fix on main and select `resume_current_tag`. The tag must match the version on main and be in its history. If no GitHub Release exists, assets are rebuilt from the tag. Otherwise the workflow reuses the published files and retries package publishing.

### Kotonoha integration

After publishing and verifying HSD files, `notify-kotonoha` requests `owayo/kotonoha`’s release workflow with this exact tag. Kotonoha checks for changes, builds 13 KNM files, verifies them against HSD and attaches them to its release. There is no polling, and trials, dictionary-only builds and failed publications send no notification.

Deploy the receiver on Kotonoha’s default branch first. A dedicated GitHub App installed only on Kotonoha needs read and write access to Actions. Keep its client ID in an Actions variable and its key in a secret. The notification job uses a short-lived installation token limited to Kotonoha Actions and revokes it when the job ends. The source repository’s own token cannot dispatch actions in another repository.

Missing configuration, a removed installation or a dispatch error fails the notification job. HSD is already public. Fix the configuration and rerun that job. Kotonoha queues requests and skips stale and duplicate notifications. A successful dispatch confirms acceptance only. Check Kotonoha Actions for the final result.

For a dictionary pull request, run Build Dictionaries on that branch and retrieve the artifact as described in the [local build guide](dictionaries.md#local-builds).
