# 開発

日本語 | [English](development.md)

Makefile は `mise exec --` 経由でツールを呼び出すので、`mise activate` を実行していなくても `mise.toml` で指定した版を使えます。

[設計判断の記録](adr/README.md)に、採用した方針と見直す条件をまとめています。脆弱性を見つけたときは[非公開の報告窓口](../SECURITY.md)を使ってください。

## 準備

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

Rust の最低対応版はルートの `Cargo.toml` の `[workspace.package]` で指定し、両クレートで共有する。
開発用の版を更新するときは[最低対応版の決め方](adr/0001-rust-version.md)に従う。

クローンしたら、50 MB を超えるファイルや非公開の辞書入力がコミットに入るのを防ぐフックを一度だけ設定してください。

```bash
make setup-hooks
```

mise を使わずに PATH にあるツールで動かすなら `SYSTEM_TOOLS=1` を付ける（例: `make install SYSTEM_TOOLS=1`。版はそろわない）。

mise で入れられないものは OS のものを使う。`make dict` 系（`scripts/build-dict.sh`）と UniDic の取得には
git・curl・xz・unzip が、リリースの辞書の圧縮（CI）には zstd が要る。

## 検査とテスト

`make ci` は CI の quality ジョブと同じ検査（整形・clippy・テスト）で、`make check`（`make fmt-check` と `make lint`）と
`make test` からなる。

`make test` と `make lint` は、ライブラリとして使う 3 つの構成（feature なし・`analyzer`・`download`）も確かめる。
hasami-python は pyo3 の extension-module のため、macOS・Linux ではテストバイナリをリンクできない。そこで `make test` からは
外し、コンパイルは `make lint`（`clippy --workspace`）で確かめる。make のターゲットが無い操作は、コマンドの前に
`mise exec --` を付ける。

```bash
# Python バインディングを含むワークスペース全体のビルド（make build はルートのクレートだけ）
mise exec -- cargo build --workspace

# 配布辞書を使う #[ignore] のテスト（先に make dict-download で dict/ に辞書を取る。
# -- --ignored だけにすると、ネットワークを使うテストまで走る）
mise exec -- cargo test --locked --workspace --exclude hasami-python -- --ignored distributed
```

辞書全体を走査する操作（`info --verify`・`export`・`export-sentence-exceptions`）の性能を変えたときは、変更前後のバイナリを
`scripts/bench-dictionary-tooling.py` に渡して交互に測る。出力（検証の報告・CSV・例外表）が変更前後で
一致することもスクリプトが毎回確かめる。例外表だけを測るには `--job exceptions` を指定する。
測定例は[配布辞書 3 種からの例外表の抽出](measurements/sentence-exceptions-20261128/README.ja.md)と
[CSV 出力時のメモリ確保と CPU 時間](measurements/dictionary-export-20261223/README.md)を参照。

```bash
mise exec -- python scripts/bench-dictionary-tooling.py   --before <変更前のhasami.exe> --after <変更後のhasami.exe>   --dict dict/ipadic.hsd --dict dict/ipadic-neologd-sudachi.hsd   --rounds 7 --output <出力先>/tooling.jsonl
```

解析（`tokenize`・`bench`）の費用は、版どうしの CLI を `scripts/bench-tokenize.py` に渡して交互に測る。入力は
Issue #119 と同じ 20 種の文を数値を変えて並べた 6,000 行（`--repeat` 回並べる。既定 20）で、`--case` で錨の
文字を含まない文（`plain`）、錨はあるが補正の当たらない文（`idle`）、単位の多い長い 1 行（`units`）にも替えられる。
macOS は `/usr/bin/time -l` の命令数、Linux は `perf stat`、Windows は論理 CPU 1 個に固定した `QueryProcessCycleTime`
のサイクルを記録し、分かち書きの出力が版どうしで一致するかも確かめる。辞書の形式は版で変わるので、版ごとに
読める辞書と組にして渡す（最初の組が基準）。全フィールドの一致はこのスクリプトでは見ない（上の比較と
`src/analyzer/gating_tests.rs` で確かめる）。

```bash
mise exec -- python scripts/bench-tokenize.py --output <出力先>   --variant v26.10.107=<旧版のhasami>=<旧版のipadic.hsd>   --variant after=target/release/hasami=dict/ipadic.hsd
```

## CLI の実装

`src/main.rs` がコマンドを振り分け、`build`・`merge` の引数と実行は `src/cli/build.rs`、
`repair` は `src/cli/repair.rs`、配布辞書を扱う `dict` は `src/cli/dict.rs` に置く。
`build`・`merge`・`repair` 共通の CSV 入力・メタデータ・辞書の書き出しは `src/cli/write.rs`、
`tokenize` の入出力・並列処理・書式化は `src/cli/tokenize.rs` が受け持つ。
`src/cli/` はバイナリ専用で、ライブラリの公開 API には含めない。

標準入力の処理は `process_input` が `Read` と `Write` を受け、実際の標準入力・標準出力への接続は
`run` が行う。入力の分割位置や割り込み、壊れた UTF-8、読み書きと flush の失敗は、
読み書き先を差し替える単体テストで確かめる。読み込む前に出力を flush すること、壊れた行の手前にある
完結した行だけを出すこと、並列でも入力順に出すことを保つ。

## 辞書

辞書の衝突や未知語をコーパスで調べるには `scripts/audit_morphology.py` を使う。
同一入力を変更前後の辞書で解析し、未知語に加えて読み・品詞・語の境界の変化を確認する。
未知語率は正答率ではないので、候補の文脈と修正の副作用を確認する。
入力資料のファイル名・書名・本文・文脈付き解析結果は公開記録やコミットに含めない。
共有する記録には集計値と修正の根拠を残し、説明やテストの例文は独立に作成する。

配布辞書はリポジトリに置かず、リリースの添付ファイルで配る。開発で `dict/` に辞書が要るときは、この版のリリースから
取るか、上流のソースから作る（`dict/*.hsd` は `.gitignore` 済み）。
独自 CSV は非公開リポジトリで管理し、公開側では `dict/` 全体を追跡しない。
辞書を構築する場合だけ、[辞書ガイド](dictionaries.ja.md) の手順で非公開側の main の HEAD を取得する。
通常のビルドと CI は非公開 CSV なしで実行できる。

```bash
make dict-download        # この版（Cargo.toml の version）のリリースの 3 辞書を dict/ に取る
make dict                 # 上流のソースから作る
```

作り方と辞書ごとのターゲット（`make dict-ipadic` など）は [辞書ガイド](dictionaries.ja.md) の「辞書のローカルビルド」、
配布辞書をその場で直す `make dict-repair` は [辞書の修復](dictionary-repair.ja.md) にある。

## CI

通常の CI（`.github/workflows/ci.yml`）は `main` への push と `main` に向けたプルリクエストで動く。
変更が `docs/` 以下とルートの `README.md`・`README.*.md` に限られる場合は省く。手動実行では変更ファイルを問わない。

Ubuntu の Quality ジョブで `make setup` と `make ci` が通ると、Build ジョブがリリースと同じ 6 ターゲット
（Linux の x86_64・ARM64 に各 GNU・musl、macOS の Apple Silicon、Windows の x86_64）をビルドする。
[macOS の検査とビルド](adr/0002-macos-ci.md)は同じランナーで行い、ビルド前に `make setup` と `make ci` を実行する。
Windows ではビルド前に `cargo test` を直接実行する。辞書ソースと入力のテストは別の Ubuntu ジョブで行う。

Windows のローカルで `make ci` を実行するときは、Git for Windows のシェルを明示する。
辞書ソースの Python テストも Bash を使うので、Git for Windows の `bin` を PATH の先頭に置く。
System32 の `bash.exe`（WSL の起動用）では、この Windows 向けのテストを実行できない。

```powershell
$env:MISE_LOCKED = '1'
make SHELL=C:/PROGRA~1/Git/bin/sh.exe setup
make SHELL=C:/PROGRA~1/Git/bin/sh.exe ci
$env:PATH = "C:\Program Files\Git\bin;" + $env:PATH
mise exec -- python -m unittest discover -s scripts -p 'test_dictionary_*.py'
```

どのジョブも `.github/actions/setup-mise`（jdx/mise-action）で mise.toml の版のツールを入れる。mise 自身は、公開から
14 日たった最新の版になる。`mise.toml` の版を変えたら `mise.lock` を作り直す（CI は lock の URL と SHA-256 で取る。
トークンが無いと GitHub API の制限で記録が黙って欠ける）。

```bash
MISE_GITHUB_TOKEN=$(gh auth token) mise lock --platform linux-x64,linux-arm64,macos-arm64,windows-x64
```

`mise.lock` は書式 1 のまま持つ。CI の mise が書式 2 を読めるのは 2026.9.7 からなので、CI の mise がそれ以上になるまで
`mise lock --upgrade` はしない。lock は CI の mise と同じ版の mise で作る。

## リリース

GitHub Actions の Release（`.github/workflows/release.yml`）を手で動かす（Actions > Release > Run workflow）。
版は `yy.m.counter`（例: `26.9.104`）で、同じ月のうちは counter を 1 つずつ上げ、月が変わると 100 から数え直す
（月は日本時間で切る）。Release はタグを切る前に、上流版に変更がなくても独自辞書を含めて辞書と例外表を構築・検証し、
例外表の差分があればコミットする。その後、版を上げた Cargo.toml と Cargo.lock を `chore(release): v<バージョン>` の 1 行でコミットし、タグを切る。タグ名と注釈には同じ `v<バージョン>` を使う。6 ターゲットの
バイナリと、タグのソースから作った配布辞書（`dict-build.yml` を呼ぶ）をリリースに添付する。

試行（`dry_run`）でも本番でも、次の版を `Cargo.toml` と `Cargo.lock` に反映した後、`cargo metadata --locked` で全メンバーの版が採番結果と一致するか確認する。
試行では差分を表示して終了し、コミット、タグの作成、ビルド、公開は行わない。

配布する CLI は `hasami-<バージョン>-<ターゲット>.tar.gz`（Windows では `.zip`）にまとめる。辞書のファイル名は [配布辞書](dictionaries.ja.md) を参照。

### パッケージの公開

Release は同じタグから Linux（GNU）の x86_64 と ARM64、macOS の Apple Silicon、Windows の x86_64 向けに Python wheel と CLI の platform gem を作る。GitHub Release の添付と SHA-256 を検証した後、`hasami-nlp` を PyPI・RubyGems・crates.io に公開する。Rust の git 依存の名前は `hasami`。公開時は Cargo が作ったアーカイブから crates.io 用の `hasami-nlp` を作る。

公開元は `owayo/hasami` の `release.yml`。GitHub Environment は PyPI が `pypi`、RubyGems が `rubygems`、crates.io が `crates-io`。いずれも `main` からの実行を許可する。PyPI と RubyGems は初回から Trusted Publishing を使う。crates.io は初回だけ `crates-io` Environment のトークン（`hasami-nlp` の `publish-new`）を使う。初回公開後、crate の Settings に Trusted Publisher を登録し、GitHub の Secret を削除してトークンを失効させる。

公開の途中で失敗したら、同じ実行の失敗ジョブを再実行する。すでに公開した版はレジストリの内容と照合する。

RubyGems の初回公開では `rubygems` Environment の所有者 ID 用の変数に gem の所有者の数値 ID を入れる。RubyGems の Pending Trusted Publishers 画面に表示される。

タグ作成後にワークフロー自体を修正する場合は、修正を main に入れて `resume_current_tag` を選ぶ。main の Cargo.toml と同じ版のタグが main の履歴にあることを確かめ、GitHub Release が未作成ならそのタグから全配布物を作り直す。すでに公開済みなら、既存の添付を使ってパッケージ公開だけを再実行する。

### HSD 公開後の Kotonoha 連携

Release の `notify-kotonoha` ジョブは、HSD の公開と添付の検証が成功した後に
`owayo/kotonoha` の `release.yml` を起動する。公開した hasami のタグを固定して渡し、
Kotonoha 側で変更の判定・13 KNM のビルド・HSD との結合検証・Release への添付まで行う。
`dry_run`、辞書だけの試作ビルド、公開・検証に失敗した実行では通知しない。定期チェックは使わない。

専用 GitHub App に **Actions: Read and write** だけを許可し、`owayo/kotonoha` のみにインストールする。
`notify-kotonoha` が参照する Actions 変数に Client ID、シークレットに秘密鍵を登録する。
通知ジョブは Kotonoha の Actions だけに絞った短命の installation token を生成し、ジョブ終了時に失効させる。
Kotonoha の受信側を先に既定ブランチへ反映する。
リポジトリが同じ所有者でも、このリポジトリの `GITHUB_TOKEN` は Kotonoha の Actions を起動できない。

未設定・App の削除やインストール解除・通知失敗は `notify-kotonoha` を失敗にする。HSD は公開済みなので、
設定を直して失敗ジョブだけを再実行する。Kotonoha はキューで処理し、同じ HSD の重複通知や古い通知では再公開しない。
通知の成功は Kotonoha の実行開始要求を受け付けたことを示す。ビルド・公開の結果は Kotonoha 側の Actions で確認する。

辞書を変える PR では、Build Dictionaries（`.github/workflows/dict-build.yml`）をブランチで動かす。リリースと同じ手順で
作った辞書を artifact で受け取れる（手順は [辞書ガイド](dictionaries.ja.md) の「辞書のローカルビルド」）。
