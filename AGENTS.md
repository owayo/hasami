# hasami - 高速日本語形態素解析エンジン

## プロジェクト概要
Rust製の日本語形態素解析エンジン。外部エンジン（MeCab等）に一切依存せず、ゼロベースで構築。

## 技術スタック
- **言語**: Rust (2024 edition, MSRV 1.100。let chains を使う)
- **ツールの版**: `mise.toml` で固定（Rust 1.100.1（minimal + clippy・rustfmt・rust-src）・Python 3.13・Ruby 4.0.10・uv・maturin）。
  Rust のメジャー版かマイナー版を更新したら、両クレートが継承する `[workspace.package]` の `rust-version` と日英の README の最低対応版もそろえる。
  `eval/` の uv も mise の Python を使う（`UV_PYTHON_PREFERENCE=only-system`）。
  版ファイル（.python-version など）や cargo install / pip install で入れない。CI は `.github/actions/setup-mise`
  （jdx/mise-action の v5 をコミット SHA で固定し、`minimum_release_age: 14d` と `cache: false` を渡す。mise 自身の版は書かず、
  公開から 14 日たった最新の版になる。GitHub のトークンはこのアクションの中でだけ使われるので、GitHub から取るツール
  （`aqua:`・`github:`）は `tools` に挙げてここで入れる）でジョブに要るツールだけを入れる。`make ci` を回す
  CI の Quality と Build では、`mise exec` が mise.toml の全ツールを入れないよう `MISE_DISABLE_TOOLS` で Rust 以外を外す
  （名前は mise.toml の書き方のまま。`uv` のような短い名前は効かない）。workflow の env は `MISE_LOCKED=1`。版は公開から
  14 日たったものを選び、変えたら `MISE_GITHUB_TOKEN=$(gh auth token) mise lock --platform linux-x64,linux-arm64,macos-arm64,windows-x64`
  （トークンが無いと GitHub API の制限で記録が黙って欠ける）。`mise.lock` は書式 1（書式 2 を読めるのは mise 2026.9.7 から。
  CI の mise がそれより古いと「rust@… is not in the lockfile」で落ちる。`mise lock --upgrade` は CI の mise が 2026.9.7 以上に
  なってから）。lock は CI の mise と同じ版の mise で作る（新しい mise も既存の書式 1 は保つ）。
  zstd（辞書の圧縮）と git・curl・xz・unzip は mise で入れられないので OS のもの
- **辞書**: mmap-native バイナリ形式 (.hsd v6) + bytemuck Pod 構造体。ロード時はヘッダと小さな表だけ検査
- **Trie**: 文字単位 Double-Array Trie（文字を出現頻度順に符号化、単独の末尾は TAIL に圧縮、ゼロコピー mmap 参照）
- **解析アルゴリズム**: ラティス構築 + Viterbi（コスト最小化、文分割最適化、転置した接続行列）。
  文字ごとの前計算（trie の符号・文字種・同じ文字種の長さ）のあと、構築と Viterbi を 1 回の走査で行う
  （ノードを作るときに最良の前ノードを決め、終了位置ごとの列に入れる）。経緯と数値は `docs/performance.md`
- **文字列管理**: 素性レコード（品詞・活用型・活用形の番号と読み・発音・原形）を重複排除して格納。
  読み・発音のカタカナは 1 字 1 バイトに詰める。最良パスのトークンを作るときだけ復号する
- **Python バインディング**: PyO3 + maturin
- **C FFI**: `extern "C"`。C ライブラリの固定シンボルは `c-api` feature で公開

## プロジェクト構造
```
hasami/
├── src/
│   ├── lib.rs          # ライブラリエントリポイント（sentence 以外のモジュールは `analyzer` feature）、include_hsd! マクロ
│   ├── main.rs         # CLI のコマンド振り分けと、書き出し・ベンチマーク・情報表示
│   ├── cli/            # CLI 用。dict.rs は Python と共有。Rust ライブラリの公開 API には含めない
│   │   ├── build.rs    # build・merge の引数と実行
│   │   ├── dict.rs     # dict の引数と実行（配布辞書の取得・配置・状態確認）
│   │   ├── repair.rs   # repair の引数と実行（修復・削除・降格・追加マージ）
│   │   ├── tokenize.rs # tokenize の入出力・並列処理・書式化（process_input は Read / Write を受ける）
│   │   └── write.rs    # build・merge・repair 共通の CSV 入力・メタデータ・辞書の書き出し
│   ├── dict/
│   │   ├── mod.rs      # DictEntry, UnkEntry, ConnectionMatrix（解析側でも使う型）
│   │   ├── builder.rs  # DictBuilder（CSV 読み込み・repair・書き出し）。`build` feature
│   │   └── sentence_like.rs  # repair --drop-sentence-like-nouns の判定（IPAdic の語の列が文や句になるか）
│   ├── hsd/            # 辞書形式 v6 (.hsd)
│   │   ├── mod.rs      # DictError
│   │   ├── container.rs  # 64B ヘッダとセクション表（id で引く、64B 境界）
│   │   ├── trie.rs     # 文字単位 Double-Array Trie（構築・検索・全件検証）
│   │   ├── records.rs  # ENTRIES（左右同一なら4B、それ以外は6B）・未知語・文字種の固定長レコード
│   │   ├── features.rs # 素性レコード（varint、カタカナ詰め、重複排除）
│   │   ├── varint.rs   # LEB128 varint（u32、最大 5 バイト）の読み書き。素性レコードと trie の末尾レコードで共有
│   │   ├── strtab.rs   # 品詞・活用型・活用形の文字列表
│   │   ├── meta.rs     # メタデータ（name, pos_scheme, sources, repairs, ...）
│   │   ├── writer.rs   # DictBuilder の中身 → セクション（一時ファイル + rename で書き出し）
│   │   ├── reader.rs   # Dictionary（mmap / 所有バッファ / 'static の参照）、ロード時検査、verify、export 用の列挙
│   │   └── tests.rs    # 往復・再現性・支配エントリの除去・壊れたファイルの拒否
│   ├── char_class.rs   # 文字分類（未知語処理）。辞書は BMP の文字種表を持ち、解析では表を引く
│   ├── sentence/       # 辞書不要の文分割
│   │   ├── mod.rs      # 規則 1〜9、Splitter（split / split_with_breaks / split_fragments / chunk_ends）、判定関数
│   │   ├── exceptions.rs  # 例外表の照合（左の境界、続きの語・文頭の語、字幅の畳み込み）と抽出規則
│   │   ├── index.rs    # 例外表の索引（錨の列 + 鍵の頭 3 字の表）。build.rs と共有
│   │   ├── chars.rs    # 文末記号・字幅の畳み込み・字種。build.rs と共有（std 以外に依存しない）
│   │   ├── builtin_exceptions.txt     # 組み込みの例外表（hasami export-sentence-exceptions が生成）
│   │   └── builtin_exceptions.NOTICE  # 例外表を含むものを配布するときに添える表示
│   ├── pos.rs          # 品詞の正規化（CoarsePos、IPAdic 系・UniDic 系）、否定の判定、モーラ数
│   ├── kana.rs         # 仮名の字幅・濁点の写像（読みの補完・モーラ数）、カタカナだけの文字列か（解析と辞書の修復で共有）
│   ├── anchors.rs      # 補正の段と下調べ（AsciiPlan）が発火しうる文字（錨）の有無。各段の may_apply / may_find が使う
│   ├── lattice.rs      # ラティス構築 + Viterbi、Token と素性の述語（is_uninflected・is_known_base_form・is_fixed）、
│   │                   # トークンの組み立て（既知語キャッシュ、品詞などの Arc は解析器ごと）、
│   │                   # 合成トークンの単語コスト（combined_word_cost）、最良パスの読みの補正の順序
│   ├── lattice/        # 最良パスの補正の段（hoka・idiom・particle・math_value・seismic・homographs・rank・katakana_area・
│   │   │               # rendaku・placeholder）
│   │   ├── homographs/ # 同形語の選び直し。common_nouns（近くの内容語で語義を絞る）、function_nouns・interrogatives
│   │   │               # （機能語との並びで決まる読み。引用の中でも同じ）、english
│   │   ├── rendaku.rs  # 複合語の後ろの要素の連濁のうち、読みだけを補う語（会社・不足）
│   │   ├── placeholder.rs # 伏せ字の「〇〇」を 1 語にまとめてマルと読む
│   │   └── context.rs  # 一度の解析で段が共有する文脈（元の入力と絶対位置、引用の範囲の遅延索引、補正した範囲の記録）
│   ├── numeric.rs      # 最良パスの数詞列の走査、識別子の保護、助数詞の読みを補正する順序。`analyzer` feature
│   │   ├── ascii.rs    # ASCII の数量（小数・桁区切り・単位）の合成と、識別子の保護（AsciiPlan）
│   │   ├── counter.rs  # 位・助数詞の判定（品詞・表層形・読み・発音）と音便の系列
│   │   ├── euphony.rs  # 数詞の語尾と助数詞の音便。「何」に続く助数詞にも使う
│   │   ├── fullwidth.rs # 純全角整数と一文字助数詞の数量合成
│   │   ├── kanji.rs    # 位を省いた漢数字（万・億・兆を挟む形を含む）と確認済みの二字数量の合成
│   │   ├── interrogative.rs # 「何」に続く位・助数詞の読み（何百・何本・何分）
│   │   ├── japanese_boundary.rs # 和文カンマの区切りと年の終端の判定
│   │   ├── month.rs    # 水平空白を挟む暦月（「3 月」）と「一一月」の読み
│   │   ├── native.rs   # 人・日・日間・つ・箱・口などの和語読み
│   │   └── year.rs     # 標準数詞に直結する年の末尾4をヨネンへ補正
│   ├── analyzer.rs     # 高レベルAPI（Analyzer: Arc<Dictionary> + ワークスペース）、置き場所（data_dir）と既定の探索
│   ├── download/       # リリースの配布辞書の取得（`download` feature）
│   │   ├── mod.rs      # 目録（Catalog・DistributedDict）、download・verify・install、zstd の展開、HTTP（ureq）
│   │   └── tests.rs    # 127.0.0.1 の小さな HTTP サーバーを相手にした取得のテスト
│   └── ffi.rs          # C ABI インターフェース
├── dict/               # 非公開入力の別 checkout と、作った・取った配布辞書（公開側では全体を追跡しない）
│   ├── user/           # ユーザー辞書CSV（make dict-neologd でマージ）
│   ├── user-remove/    # repair --remove に渡す削除リスト（make dict-repair で全件適用）
│   └── foreign-names/  # 外国人名の許可・拒否リストと、任意で適用するフルネームの削除リスト
│       ※ 配布辞書（ipadic / ipadic-neologd / ipadic-neologd-sudachi.hsd）はリリースの添付ファイルで配る。
│         make dict で作るか make dict-download で取る。unidic-cwj.hsd / unidic-csj.hsd は make dict-unidic-cwj/csj
├── scripts/
│   ├── build-dict.sh          # 配布辞書 3 つを dictionary-sources.json の取得版から作る（Makefile の dict 系と CI が呼ぶ）
│   ├── dictionary_sources.py # 上流の最新 HEAD・Sudachi raw の公開版と ZIP の SHA-256 を解決する
│   ├── dictionary-sources.json # 検証済みの取得版。Actions が変更を自動コミットする
│   ├── dictionary-inputs.json # 非公開の独自辞書リポジトリと取得ブランチ（main）
│   ├── dictionary_inputs.py # 独自入力の版・存在・未コミット変更を検証
│   ├── convert_sudachi_raw.py # SudachiDict の raw CSV → IPAdic 体系の MeCab CSV
│   ├── convert-unidic-csv.py  # UniDic CSV → IPAdic互換フォーマット変換
│   ├── find_foreign_names.py  # 外国人名の削除リストを生成（Unihan の字音と照合）
│   ├── bench-dictionary-download.py # 配布辞書の取得の性能比較（ローカル HTTP、変更前後を交互に）
│   ├── bench-dictionary-tooling.py  # 辞書の全件検証・CSV 出力・文分割の例外表抽出の性能比較
│   └── bench-tokenize.py            # 解析の費用の版どうしの比較（Issue #119 の固定入力。命令数・サイクル・出力の一致）
├── hasami-python/      # Python バインディング (PyO3)
│   ├── src/lib.rs      # Analyzer() は Rust の load_default() を使う。dict コマンドは src/cli/dict.rs を共有
│   ├── python/hasami/  # 公開クラスと python -m hasami dict の入口
│   ├── README.md       # PyPI の説明文（pyproject.toml の readme）
│   ├── build.rs        # PyO3 拡張モジュール向けリンク設定
│   ├── Cargo.toml
│   └── pyproject.toml
├── .github/actions/setup-mise/  # jdx/mise-action で mise.toml のツールのうちジョブに要るものを入れる
├── .github/workflows/
│   ├── ci.yml          # Ubuntu の Quality と、リリースと同じ 6 ターゲットの Build。macOS の検査も Build で行う
│   │                   # （Linux ARM64 は ubuntu-24.04-arm でそのまま作る。Windows は make を使わず、Build で cargo test も回す）
│   ├── dict-build.yml  # 配布辞書を作り、検証・受け入れテスト・例外表との照合・圧縮・目録を経て artifact に上げる
│   │                   # （release.yml がタグで呼ぶ。辞書を変える PR ではブランチで手で動かす）
│   ├── dict-update.yml # 最新の取得版と SHA-256 を解決し、辞書・例外表・通常の CI を検証して自動コミット
│   └── release.yml     # タグのバイナリ・辞書・wheel・gem を添付し、hasami-nlp を PyPI・crates.io・RubyGems に公開する
├── build.rs            # 例外表の索引と版の識別子を作る（src/sentence/index.rs・chars.rs を #[path] で共有）
├── Cargo.toml          # ワークスペース + メインクレート
├── Makefile            # 開発用タスク（make help で一覧。ツールは mise exec -- 経由で呼ぶ。CI の quality は make setup と make ci）
├── mise.toml           # ツールの版（Rust・Python・Ruby・uv・maturin）
├── mise.lock           # mise.toml のツールの URL と SHA-256（linux-x64・linux-arm64・macos-arm64・windows-x64）
├── docs/               # README から分けた文書（辞書・修復・解析の仕組み・Rust / Python / C の API・ベンチマーク・開発）と設計の記録
├── README.md           # 日本語が既定。Cargo.toml の [workspace.metadata.project-standard] で readme-languages = ["ja", "en"]
└── README.en.md        # 英語版。節の順序・利用例・リンクを日本語版とそろえる
```

README から直接リンクする `docs/` の文書は `*.ja.md` が日本語版、`*.md` が英語版。例や測定値を変えたら両方を更新する。

## 設計判断の記録

重要な判断は `docs/adr/` に連番で 1 件ずつ記録する。背景、比較した案と採否の理由、影響、見直す条件を書き、
[一覧](docs/adr/README.md) に番号、題名、状態と本文へのリンクを追加する。方針を変えたら旧記録を残し、
新旧の記録を相互にリンクして一覧の状態を更新する。

## feature
- feature なし（`default-features = false`）: 辞書不要の文分割 `sentence` だけ。依存は無い（noslop がこの構成で使う）
- `analyzer`: 形態素解析。`sentence` 以外のモジュール（analyzer・char_class・dict・ffi・hsd・lattice・pos）と
  再エクスポート（`Analyzer`・`DictEntry`・`DictError`・`Dictionary`・`Token`・`CoarsePos`）、`include_hsd!` マクロ。
  依存は memmap2・bytemuck
- `c-api`: `analyzer` を含み、`ffi` の5関数を C の固定シンボル名で公開する。C ライブラリのビルドは `docs/c-api.ja.md`
- `download`: リリースの配布辞書の取得（`hasami::download`）。`analyzer` を含む。依存は ureq（rustls・platform-verifier）・
  sha2・tempfile・serde・serde_json・ruzstd（C のライブラリを使わない zstd の展開）。noslop などの利用側が
  自分で HTTP・検証・置き方を書かずに済むように公開している
- `build`: 辞書の構築・修復・書き出し（`DictBuilder`・`write_lexicon_csv`・`hsd::writer`）。`analyzer` を含む。依存は csv・encoding_rs
- `cli`: `hasami` コマンド（`[[bin]]` の required-features）。`build` と `download` を含む。既定（`default = ["cli"]`）
- `sentence` はほかのモジュールに依存しない（`pos`・`analyzer` が `sentence` を使う片方向）。`sentence` の doc から
  解析側の項目へ rustdoc のリンク（`` [`crate::pos`] `` など）を張ると、feature なしの `cargo doc` で壊れる
- CI（`make ci`）は feature なし・`analyzer`・`download` の 3 構成でも `clippy --lib -D warnings`（`make lint`）と
  `test --lib`（`make test`）を回す
  （`download` のテストのうち本物の辞書を作るものは `build` feature のときだけ）

## 主要API
- `Analyzer::load(path)` - .hsd 辞書ロード（mmap、IPAdic で ~1ms）
- `Analyzer::tokenize(text)` - 形態素解析（壊れた辞書の不正な参照で panic）
- `Analyzer::try_tokenize(text)` - 形態素解析（不正な参照は `DictError::Corrupt`。FFI・Python はこちら）
- `Analyzer::load_default()` - `HASAMI_DICT` → 置き場所の `*.hsd`（推奨順）の順に辞書を探す。無ければ `DictError::NotFound`
  （メッセージは `hasami dict download` を案内する）
- `analyzer::data_dir()` - 置き場所（`HASAMI_DATA_DIR` → `$XDG_DATA_HOME/hasami` → `%LOCALAPPDATA%\hasami`（Windows。
  `HOME` より先）→ `~/.local/share/hasami`）。`default_dict_path()` が探し、`hasami dict download` が置く。
  `analyzer::preferred_dict_in(dir)` はその中で既定に選ぶ辞書（`DISTRIBUTED_DICTS` の推奨順 → ほかの `*.hsd` の名前順）
- `download::catalog(tag)` / `catalog_from(url)` - リリースの目録 `dictionaries-<版>.json`（旧版・ミラーは `dictionaries.json`）（`Catalog`: hasami_version・
  format_version・recommended・`DistributedDict` の列）。`catalog(tag)` は目録の版がタグと合うことも確かめる
- `download::download(&dict, dir, DownloadOptions { base_url, compressed, force, progress })` - 取得して置く。既定の取得元は
  `CURRENT_TAG`（`v<この版>`）のリリース。`.hsd.zst` があれば展開し、受け取ったものと展開したものの大きさと SHA-256、
  `Dictionary::load` を確かめてから一時ファイルを rename。正しいファイルがあれば通信しない。目録のファイル名は
  置き場所の外を指せない（`[A-Za-z0-9._-]`、`.` 始まりを拒む）。`DistributedDict::new(name, size, sha256)` で
  利用側が値を固定して渡せる（noslop はこの形）
- 圧縮版が HTTP 404 の場合だけ非圧縮版に切り替える（ほかの通信・検証・展開エラーでは切り替えない）。
  `download::Client::new(HttpOptions { proxy, user_agent })` で目録・辞書に共通の HTTP 設定を渡せる。
  `ProxySetting::{Env, None, Url}` で環境変数・無効・明示指定を選ぶ。
  `Client::download_with_events` は非圧縮版を要求する前に `DownloadEvent::UncompressedFallback` を通知する。
  切り替え時の `progress` は受信 0・非圧縮版の全体量で呼び直す
- `download::verify(path, &dict)` / `download::install(file, Option<&dict>, dir, force)` / `Catalog::from_dir(dir)`（目録を作る）
- `hsd::FORMAT_VERSION` - 読み書きする辞書の形式の版（目録の `format_version` と比べる）
- `Analyzer::tokenize_sentences(text, &SplitOptions)` - 文ごとの範囲とトークン列
- `LatticeWorkspace::tokenize_into(text, &dict, offset, &mut out)` - 前分割なしで 1 チャンクを解析し、位置をずらして `out` に足す
- `analyzer::{format_mecab, format_wakachi}` / `{push_mecab, push_wakachi}` - 出力の書式化（push は既存の String に足す）
- `hasami::sentence::{split, Splitter}` - 辞書不要の文分割。解析の前分割も `Splitter::chunk_ends`（例外語の内側で切らない）
- `Splitter::split_with_breaks(text, &breaks)` - 改行とみなすバイト位置を別に渡す分割（括弧の外側で区切る）
- `Splitter::split_fragments(text)` / `split_fragments_with_breaks(text, &breaks)` - 文を括弧の内側の文末記号でも
  区切った断片（一文の長さを測る用途）。断片は文の境界をまたがず、文末記号に続く閉じ括弧は前の断片に付く。
  括弧の内側の改行では区切らない。形態素解析の前分割の `chunk_ends` は断片の代わりにならない
- `sentence::{is_sentence_ender, ascii_run_is_ender, closing_bracket, is_closing_bracket}` - 分割と同じ基準の判定関数
- `sentence::BUILTIN_EXCEPTIONS_VERSION` - 例外表の版（`語の数-語の FNV-1a 64`。build.rs が生成）
- 例外表を変えたら `hasami export-sentence-exceptions --dict dict/ipadic-neologd-sudachi.hsd --output src/sentence/builtin_exceptions.txt`
  で作り直す（字幅を畳み、抽出規則を満たすことをテストが確かめる）。索引は build.rs が作るので手で作らない
- `Token::coarse_pos()` / `is_negation()` / `mora_count()` - 品詞の正規化・否定・モーラ数（`src/pos.rs`）
- `Token` - `surface`, `start`, `end`, `pos`, `conj_type`, `conj_form`, `base_form`, `reading`, `pronunciation`,
  `word_cost`, `is_known`（活用型・活用形が無い語は空文字列）。半角空白・タブ・改行（char.def の SPACE）は
  MeCab と同じく読み飛ばしてトークンにしない（前後の語を直接つなぐ。`Node::start` はつなぐ位置で、表層は
  `ChunkChars::skip_spaces` の位置から）
- `Dictionary::load(path)` / `Dictionary::verify()` / `Dictionary::for_each_entry(cb)` / `Dictionary::lookup(text)`
- `Dictionary::surfaces()` - 全表層形（重複なし、バイト順）。`hsd::trie::Trie::for_each_key(cb)` が
  キーごとの `String` を作らずに貸し、`Dictionary` 側は 1 本の緩衝と (群, 位置, 長さ) で持つ
  （`verify`・`export`・`repair` が通る。`Trie::keys()` はこれを集めた `Vec<(u32, String)>`）
- `Dictionary::for_each_surface(cb)` は全表層形を順不同で一度ずつ貸し、件数を返す。
  `export-sentence-exceptions` はこの列挙中に文末記号を含む語を選び、例外表をバイト順で出力する。
- `Dictionary::from_static(bytes)` / `hasami::include_hsd!(path)` - 実行ファイルに埋め込んだ辞書を複製せずに読む（`Storage::Static`）。
  先頭は 8 バイト境界（型付きスライスが要るのは 4 だが `from_bytes` の所有バッファにそろえた）。マクロは 64 にそろえる
  （セクションがキャッシュラインに乗る）。境界になければ複製に切り替えずに `DictError::Invalid`（辞書でなければ先に `NotHsd` など）。
  `Dictionary::from_bytes(bytes)` は 8 バイト境界の `Vec<u64>` に複製する。C FFI・Python はパス指定の mmap だけで、メモリから読む入口は無い
- `DictBuilder` - MeCab形式CSVから辞書構築。`write_hsd(path, &opts, progress)` でファイル、`build()` でメモリ上の辞書
- `DictBuilder::load_hsd(path)` - 既存辞書からインポート（マージ・repair 用。支配エントリを除いた辞書は拒否）
- `hasami::dict::write_lexicon_csv(&dict, w)` - MeCab 形式 CSV（13 列、活用型・活用形付き）に書き出す
  `Dictionary::for_each_lexicon_row` は 1 行分の文字列を貸す。活用型・活用形の `*` はそのまま書き出す。
  `for_each_entry` は `DictEntry` を保持する処理で使う。どちらも `EntrySlice::visit_group` で群の末尾を検査する。
- C の宣言は `include/hasami.h` に置く。構造体の配置・5 関数の宣言を `src/ffi.rs` とそろえる。
- `hasami_last_error(handle)` - C FFI の直前エラー取得（`handle == NULL` でも直近のロード失敗を参照可能）

## 辞書形式
- **ビルド**: MeCab互換CSV + matrix.def + char.def + unk.def → .hsd
- **フォーマット**: v6。64B ヘッダ + セクション表（id で引く）+ 64B 境界のセクション 18 種。リトルエンディアン機専用
  - 規範は `src/hsd/*.rs` の冒頭コメント。v5からの変更と検査条件は `docs/hsd-v6.md`、文法共有は `docs/hsd-v5.md`
  - 全通常エントリの左右文脈IDが等しい辞書はヘッダflagsのbit1を立て、`context_and_last: u16, cost: i16`の4Bで持つ。一つでも異なれば従来の6B。未知語テンプレートは変更しない
  - 品詞・活用型・活用形の組を GRAMMAR（6B/組）に共有し、素性から u32 varint の番号で参照する
  - v3 → v4 → v5 → v6で測ったこと・試したこと・見送ったことと最終の計測は `docs/hsd-format.md`。形式を見直すときはここから始める
  - v1〜v5の.hsdは読めない（`scripts/build-dict.sh`で作り直すよう案内するエラー）
  - 接続行列は転置して持つ: `costs[left_id * num_right + right_id]`（matrix.def の 1 行目は「right_id の数 left_id の数」）
  - matrix.def なしで作った辞書は、使われている文脈 ID を覆うゼロ行列を置き、メタデータに `zero_matrix=true` を書く
  - `--prune-dominated` を付けた最終辞書は flags とメタデータに記録し、`merge`・`repair` の入力にできない
  - 書き出しは同じディレクトリの一時ファイル → rename（mmap 中の他プロセスを壊さない）。一時ファイルは
    排他的に新規作成し、同名があれば `AlreadyExists` で止める。作成できなかったファイルは削除しない
- **拡張子**: `.hsd` (hasami dictionary)

## CLI コマンド
- `hasami build` - 辞書構築
- `hasami merge` - 既存辞書にCSVを追加マージ
- `hasami tokenize` - 形態素解析。標準入力の行は `-j`（既定は CPU の数）で並列に解析し、入力の順に出す。空入力は出力せず正常終了する
- `hasami bench` - ベンチマーク（`--text` の繰り返し、または `--file` でファイルの全行を 1 回として測る）
- `hasami info` - 辞書情報表示（メタデータ・セクションのサイズ。`--verify` で全件検証）
- `hasami repair` - 誤読エントリの修復・除去（範囲外の文脈 ID、壊れた発音、表記ゆれ、漢数字の人名、削除リスト、文や句を 1 語にした名詞の削除 `--drop-sentence-like-nouns <IPAdic.hsd>`、数と単位の組の固有名詞の削除 `--drop-quantity-nouns <IPAdic.hsd>`、一般語の固有名詞の降格 `--demote-common-proper-nouns <IPAdic.hsd>`、追加マージ）
- `hasami export-sentence-exceptions` - 文分割の例外表（文末記号を含む語）を辞書から抽出する（`src/sentence/builtin_exceptions.txt` の生成）
- `hasami export` - 辞書のエントリを MeCab 形式 CSV に書き出す（活用型・活用形も出る）
- `hasami dict download [NAME...]` - 配布辞書をリリースから置き場所に取る（`--all`・`--tag`・`--base-url`・`--dir`・
  `--force`・`--uncompressed`・`--quiet`・`--json`）。`hasami dict list`（通信しない。`--remote` で目録と照合）、
  `hasami dict path [NAME]`、`hasami dict install FILE`（同じディレクトリの版に合う目録か `--catalog` で確かめる。
  無ければ全件検証）、`hasami dict manifest DIR`（目録を作る。dict-build.yml が使う）
- `python -m hasami dict download` - Python からも `dict` 以下は CLI と共通。配置後は `hasami.Analyzer()` で既定の辞書を開ける
- build / merge / repair 共通: `--meta key=value`（メタデータ）、`--prune-dominated`（支配エントリを除いた最終辞書）

## ビルド・テスト
開発コマンドは `make help` を参照。ツールの版は `mise.toml` が正で、Makefile は `mise exec --` 経由でツールを呼ぶ
（activate は要らない。mise を使わないなら `SYSTEM_TOOLS=1`）。make のターゲットが無い操作は `mise exec --` を前に付ける。

```bash
make setup                # mise.toml のツールを入れ、Cargo.lock どおりに依存を取る
make ci                   # CI の quality ジョブと同じ（= make check + make test）
make check                # 整形の検査と clippy だけ（テストなし。= make fmt-check + make lint）
make lint                 # clippy --workspace --all-targets -D warnings（hasami-python のコンパイル検証を含む）と 3 構成の clippy --lib
make test                 # テスト（hasami-python は extension-module のため macOS/Linux でリンク不可なので除く）と 3 構成の test --lib
make release              # リリースビルド（--locked）
mise exec -- cargo build --workspace  # Python バインディングを含むワークスペース全体をビルド（make build はルートのクレートだけ）
make dict-download        # この版のリリースの配布辞書 3 つを dict/ に取る（配布辞書の #[ignore] テスト・例外表の作り直し用）
make dict                 # 配布辞書 3 つを上流から作り直す（= scripts/build-dict.sh）
make dict-sudachi         # 推奨辞書だけ（dict-ipadic / dict-neologd も同様）
make dict-clean           # ダウンロードした辞書ソースを削除（build-dict.sh の中間辞書は実行ごとに消える。
                          # repair 前の辞書が要るときは scripts/build-dict.sh --keep-intermediate）
target/release/hasami bench --dict dict/ipadic.hsd --file corpus.txt  # 1 行 1 文のファイルの全行を解析する時間
```

Windows のローカルでは PowerShell で `$env:MISE_LOCKED = '1'` を設定してから setup と検証を行う。
Ruby のロックは Windows とほかの OS で設定が異なり、通常の `mise install` でほかの OS の記録が消えることがある。
版を更新してロックを作り直すときはこの指定を外し、4 環境分の取得先と SHA-256 が残っていることを確かめる。
`make SHELL=C:/PROGRA~1/Git/bin/sh.exe ci` で Git for Windows のシェルを指定する。
`scripts/test_dictionary_*.py` も Bash を使うため、実行前に Git for Windows の `bin` を PATH の先頭へ置く
（System32 の `bash.exe` は WSL の起動用）。手順は `docs/development.ja.md`。
辞書取得の性能比較には `scripts/bench-dictionary-download.py` を使う。ローカル HTTP から同じ辞書を取得し、
変更前後を交互に測る。Windows では CPU 時間と最大 Working Set も記録する。
辞書全体を走査する `info --verify`・`export`・`export-sentence-exceptions` の性能比較には
`scripts/bench-dictionary-tooling.py` を使う。変更前後を交互に測り、検証結果・CSV・例外表の一致も確かめる。
過去の数値は [表層形の列挙](docs/measurements/dictionary-tooling-20261030/README.md)と
[CSV 出力の文字列の再利用](docs/measurements/dictionary-export-20270102/README.md)を参照。

独自 CSV は非公開の `owayo/hasami-dictionaries` で管理し、公開側では `dict/` 全体を追跡しない。
辞書用 CI は `scripts/dictionary-inputs.json` の取得ブランチ（main）の HEAD を毎回 `dict/` に取得する。
取得が無い・入力が欠けている場合は止める。CI は未コミット変更も拒否する。
CSV の変更は非公開側の main でコミット・push し、公開側で SHA を指定し直す必要はない。
実際に使った独自辞書のコミットは、生成した `.hsd` のメタデータ `user_dictionary` に記録する。
通常の CI と本体ビルドは非公開入力を取得しない。辞書用 CI だけが読み取り専用 deploy key
`HASAMI_DICTIONARIES_READ_KEY` を使い、Release と Update Dictionary Sources はその鍵を明示的に渡す。
ビルド済み `.hsd` の公開配布は継続する。CSV・秘密鍵・`.git` を artifact・Cargo パッケージへ含めない。
配布辞書はリポジトリに置かない（`dict/` は `.gitignore`。50MB 超と辞書入力のコミットは `.githooks/pre-commit` が止める）。
上流の取得版は `scripts/dictionary-sources.json` に記録する。`dict-update.yml` は毎日 JST 11:23 とリリース開始時に
最新の git HEAD・Sudachi raw の公開版・ZIP の SHA-256 を解決し、変更があれば 3 辞書を作って検証し、
文分割の例外表と通常の CI も確かめてから JSON と例外表を既定ブランチへ自動コミットする。
Release はそのコミットからタグを作る。タグの辞書ビルドでは最新版を再解決せず、記録した版を使う。
リリースは GitHub Actions の Release を手で動かす。タグを切った後、`dict-build.yml` がタグのソースから辞書を作り、
全件の検証・`cargo test -- --ignored distributed`・例外表との照合（`hasami export-sentence-exceptions` と
`src/sentence/builtin_exceptions.txt` の diff）・zstd -19 の圧縮・`hasami dict manifest` を通してから、バイナリと一緒に
版付きの名前で添付する（`SHA256SUMS-<版>.txt`・`THIRD_PARTY_LICENSES-<版>.md` も）。辞書を変える PR では `gh workflow run dict-build.yml --ref <ブランチ>`
で同じ手順を回し、`gh run download <run-id> -n dictionaries` で作った辞書を受け取って確かめる（辞書はコミットしない）。

解析の処理を変えたら、変更前後で全トークンの全フィールドが一致するか（同点の扱いを含む）を大きなコーパスで確かめ、
速度は変更前後を交互に走らせて比べる（負荷のあるマシンでは E コアに回されて値が倍近く揺れる。Windows の
開発機では壁時計・CPU 時間とも最小と最大で 1.4〜2.2 倍に揺れ、数 % の差は見分けられない）。
手順と過去の数値は `docs/performance.md`。版どうしの費用の比較は `scripts/bench-tokenize.py`（Issue #119 と同じ
固定入力。macOS は命令数、Linux は perf stat、Windows は論理 CPU 1 個に固定した QueryProcessCycleTime のサイクル。
Windows のサイクルを命令数として扱わない。6,000 行 1 回ではプロセス起動のばらつきが大きいので既定は 20 回並べる）。

最良パスに掛ける補正の段を足すときは、その段が発火しうる文字（錨、`src/anchors.rs`）が区間に無ければ呼ばないよう、
段のモジュールに `may_apply`（入力全体の下調べは `may_find`）を置き、解析の流れからはそれを呼ぶ（中央に条件を
書かない）。条件は「この文字が無ければ何もしない」と言い切れる必要条件にし、錨の文字が足りなければ `anchors::CHARS`
に足す。新しい段が補正の多い入力だけでなく、無関係な入力の費用も増やした退行が Issue #119（v26.10.107 から
v26.11.102 で解析の費用が約 30% 増えた）。絞り込まない参照経路（テストの `anchors::ungated`）と同じ結果になることを
`src/analyzer/gating_tests.rs` が確かめる（配布辞書の版はリポジトリの日本語の文字列リテラルを前後の文脈付きで全部流す）。

## 辞書ソースの既知の欠陥

複数の辞書ソースをマージしているため、ソース側の欠陥がそのまま解析結果に出る。
`hasami repair` で修復・除去する（詳細は `docs/dictionary-repair.ja.md`）。

| ソース | 欠陥 | 影響 | 対処 |
| --- | --- | --- | --- |
| SudachiDict | raw 辞書に発音の列が無い（旧版の変換 CSV は発音に表層形が入っていた） | 発音が読みのままだと「方法」が「ホーホー」でなく「ホウホウ」になり長音が失われる | `scripts/convert_sudachi_raw.py` は発音に読みを入れ、`repair`（常時）が同じ語の健全なエントリから長音の発音を借りるか組み立てる |
| NEologd | 表記ゆれ正規化エントリが活用語の語形を名詞として登録している | 「質の高い」→「シツノコウイ」、「概念を学ぶ」→「ガイネンヲガクブ」 | `repair --drop-ortho-variants` |
| NEologd / SudachiDict | 漢数字だけで綴られた人名・地名 | 「十五」→「トウゴ」、「二十八」→「ツチヤ」 | `repair --drop-numeral-misreadings` |
| SudachiDict | 形容詞の原形に「ー」「っ」「い」等を足しただけのエントリが 1 語につき 17〜29 件ある | 足した字が次の語の先頭を取り込み「〜ないって」→「ないっ/て」、「もういい」→「も/ういい」 | `repair --drop-elongated-adjectives` |
| NEologd / SudachiDict | かなで綴った名称の読みに別名・所属・作品名の読みがくっついている | 「高まるおそれ」→「高/まるお(マルオライフライン)/それ」、「ふじわら」→ フジワラムービック | `repair --drop-glued-readings` |
| SudachiDict | 代名詞と同じ表層の 1 文字の人名 | 「何なのか」→「ガナノカ」 | `repair --drop-ortho-variants` |
| NEologd `mecab-user-dict-seed` | 読みが別語のものに差し替わっているエントリが散在する | 「最終面接」→「イチジメンセツ」、「目標数値」→「スウチモクヒョウ」、「情報収集」→「ジョホウシュウシュウ」 | `dict/user-remove/misreading-entries.csv` に列挙して `repair --remove` |
| SudachiDict（旧版の変換） | IPAdic の文脈 ID に写し漏れ、SudachiDict の文脈 ID（接続行列の範囲外）のまま入った重複が 137 万件あった | 範囲外の ID は接続コスト 0 として扱われ、UniDic 体系の品詞の語が不当に勝つ | `scripts/convert_sudachi_raw.py` は ID を引けない語を取り込まない。古い辞書は `repair --drop-invalid-context-ids`（build / merge / repair は範囲外 ID をエラーにする） |
| SudachiDict（旧版の変換） | 活用語の原形が表層形のまま（「示し」の原形が「示し」） | 原形で動詞を引く処理（noslop の述語照合など）が空振りする | raw 変換は SudachiDict の辞書形を原形にする（「示す」「誤る」「読み込む」） |
| IPAdic | char.def が `— 。 、 「 ♪` などを SYMBOL（まとめて 1 語）にし、unk.def がその未知語を「名詞,サ変接続」にする | 辞書に無い記号の並びが句点ごと 1 つの名詞になる（「楽しみたい——。」の「——。」） | `scripts/prepare_ipadic.py` が SYMBOL を「既知語がある位置では作らない・1 文字ずつ・記号,一般」に変える |
| IPAdic | char.def の未知語の候補（group・length。hasami は MeCab と同じ意味で読む）が、ひらがなの並びを 1 つの名詞にし（HIRAGANA 0 1 2）、英数字を 1 文字に分けない（ALPHA・NUMERIC 1 1 0）。中黒・× ÷ がカタカナ・英字の範囲にある | 「なき / ゃいけないってこともないし」、「ジョン・カーター」が 1 語になって読みを補えない、「microSD×C」が 1 語 | `scripts/prepare_ipadic.py` が HIRAGANA 0 0 2、ALPHA・NUMERIC 1 1 1 にし、U+30FB・U+00D7・U+00F7 を SYMBOL にする（カタカナは 1 1 2 のまま、並び全体を 1 語にできる） |
| IPAdic | CSV が EUC-JP で、ダッシュ・波ダッシュ・マイナス等 7 字は変換表で写し先が分かれる | encoding_rs（WHATWG）の変換だと「—」「〜」「−」の語が辞書に無くなる | `DictBuilder::decode_to_utf8` が JIS の対応表（MeCab と同じ字）にそろえ、`prepare_ipadic.py` が Windows 側の「―」「～」「－」の別表記を足す |
| IPAdic | 「−」「－」を「ヒク」と読む | 文章ではハイフン代わりが多く「K−POP」が「ケーヒクポップ」になる | `dict/user-remove/misreading-entries.csv`（NEologd を含む 2 辞書） |
| IPAdic / NEologd / SudachiDict | 中国・朝鮮系の姓・名（1 文字姓の音読み、朝鮮語・普通話の字音で読む名、カタカナの外国人名） | 「金がない」→「キムガナイ」（朝鮮の姓の「金(キム)」）。「何なのか」→「ガナノカ」 | `dict/user-remove/foreign-names.csv` を `repair --remove`。生成は `scripts/find_foreign_names.py`（`docs/dictionary-repair.ja.md` の「外国人名の除去」） |
| NEologd | 一般語を「名詞,固有名詞,一般」で登録している（成果物・多角的・包括的・可視化・言語化・心理的・安全性・担当者 など） | 固有名詞を具体性の手掛かりに数える処理（noslop）で抽象的な文が具体的に見える。品詞が固有名詞なので接続も固有名詞のもの（「言語化と」が「言語 / 化 / と」に割れる） | `repair --demote-common-proper-nouns <IPAdic の中間辞書>`。IPAdic で「一般名詞 + 一般名詞を作る接尾辞」に分かれる語を `名詞,一般`（〜化はサ変接続、〜的は形容動詞語幹）にし、文脈 ID も付け替える（`docs/dictionary-repair.ja.md` の「一般語の固有名詞の降格」） |
| NEologd | 規則で拾えない一般語が固有名詞・人名になっている（ステークホルダー、原形が「ANGAGEMENT」「Youth case」の人名もあるエンゲージメント・ユースケース、爆速） | 同上 | `dict/user-remove/common-words-as-proper-nouns.csv` で固有名詞のエントリを落とし、`dict/user/common-word-fixes.csv` で一般名詞を足す |
| NEologd `mecab-user-dict-seed` | 曲名・作品名・キャッチフレーズとして、文や句そのもの（どうでしょう、作りました、個人の感想です、辻褄を合わせる、一緒に、なのか（人名））や句点付きの語（好きだ。、こんにちは。、…。（人名、読みはサイレンス））を固有名詞 1 語で登録している | 文末の表現が固有名詞 1 語になり、文末の「。」を取り込む。否定・意志の助動詞や終助詞が消え、文末の型・否定の判定が誤る（Issue #1・#2） | `repair --drop-sentence-like-nouns <IPAdic の中間辞書>`。IPAdic で文法に合う文や句（述語・助詞で終わる並び、機能語だけの並び、感動詞、記号 + 文末記号）に分かれるエントリを落とす（`docs/dictionary-repair.ja.md` の「文や句の名詞の削除」）。文末記号で終わる文は内容語 1 つ以下だけを落とし、長い作品名（やはり俺の青春ラブコメはまちがっている。）は文分割の例外表のために残す。名詞で終わる決まり文句（個人の感想）は `dict/user-remove/common-words-as-proper-nouns.csv` |
| NEologd `*-ortho-variant-dict-seed` | 漢字語をかなで書いた表記ゆれを機械的に作り、機能語・活用形と同じ形になる（ありません=有馬線、しません=志摩線、回ろう=回廊、いって=一手、しながら=品柄、および=お呼び、では=出端、きっと=キット） | 「ありません」が固有名詞、「および」「では」が名詞になり、活用形と助動詞の並びが崩れる（Issue #1・#3） | 同上（表記ゆれは名詞を含まない並びと、1 語の副詞・接続詞・連体詞・用言に限る）。削除した語の位置で助詞に勝つようになった表記ゆれ（とはい=徒輩、かじゃ=冠者、にそう=尼僧）は `dict/user-remove/misreading-entries.csv` |
| NEologd `mecab-user-dict-seed` | 数と単位の記号だけの語（50%、0.1℃、30℃（原形「30度」、読み「サンジュウドシー」））を「名詞,固有名詞,一般」で登録している（2,549 語） | 単位が数から分かれず、単位を 名詞,接尾,助数詞 にする処理（Issue #7）が効かない | `repair --drop-quantity-nouns <IPAdic の中間辞書>`。人名・組織（100%ORANGE、4℃）は残す（`docs/dictionary-repair.ja.md` の「数と単位の組の削除」） |
| `dict/user/vocab-from-training.csv`（音声合成の学習語彙） | 活用の途中で切れた動詞（やって、出さ、合わ、頑張ろう、守れない など 29 語）を文脈 ID 619（一段動詞の基本形）・コスト -5000 で入れていた。「どうか」も -5000 | 「やってきた」が やって/きた(名詞)、「どうかしら」が どうか/しら(名詞)（IPAdic の名詞「きた」「しら」と組む。Issue #3）。「出さ/ない」の「ない」が形容詞になり、意志の「う」・否定の「ない」が 1 語に埋もれる | 活用の途中の動詞を除き、「どうか」のコストを 4500 にした（「どうかお願いします」は どうか のまま）。IPAdic の 助詞,格助詞,連語「という」に勝っていた接続詞「という」（原形「というより」）も除いた |
| IPAdic / NEologd | 「深掘り」「深堀り」「腹落ち」が 1 語にならない | 「深(形容詞) / 掘り(動詞)」「深堀(人名) / り」「腹 / 落ち(接尾)」 | `dict/user/common-word-fixes.csv`（名詞,サ変接続。「深堀り」の原形は「深掘り」） |
| NEologd `neologd-adjective-std-dict-seed` | 形容詞・イ段の 143 語で、ガル接続のエントリの表層形が基本形のまま（「うそ寂しい」がガル接続） | 原形は正しい。このエントリが選ばれると活用形がガル接続になる（「くどくどしい説明」の「くどくどしい」） | 対処なし（原形の修復は不要。活用語で「活用形が基本形でも `*` でもなく原形 = 表層形」の 173 件は、この 143 件と IPAdic の「乞う(連用タ接続)」「あり(ラ変連用形)」など原形と同形の活用形だけ） |
| IPAdic | char.def が SPACE に `0x00D0`（Ð）を入れている（復帰 `0x000D` の書き間違い） | 空白は読み飛ばすので「Ð」が解析結果から消える | `scripts/prepare_ipadic.py` が `0x000D` に直す |
| IPAdic | 全角の「％」だけが 名詞,接尾,助数詞 で、半角の `%`・`‰` `℃` `°`・CJK 互換文字の単位（`㎏` `㎞` `㌢` `㍍`）は辞書に無い | 未知の記号（記号,一般）になり、数と単位をまとめる処理で句読点と同じ記号になる（Issue #7） | `scripts/prepare_ipadic.py` が「％」と同じ品詞・文脈 ID・コストの語を読み付きで足す（units.csv、181 語）。`CoarsePos` も表層形で `NounSuffix` にする（`pos.rs` の `is_unit_symbol`。語を持たない辞書でも同じ値） |
| NEologd / SudachiDict | 漢字の 1 字をカタカナにした表記ゆれ（「公キ」原形「公器」、「神キ」「王シ」「娘シ」「ト場」） | カタカナの並びの境界をまたぐので、境界をまたぐ既知語を手掛かりにする規則が誤作動する（「主人公キャリー」→「主人 / 公キ / ャリー」） | 対処なし。カタカナの並びの規則（下の「カタカナの未知語」）は 3 字以上の語だけを数え、並び全体を覆えるときだけ効くので、2 字のこれらの語では誤作動しない |


### カタカナの未知語

未知語の候補は MeCab と同じ（`UnkGrouping::for_each_len`）。候補ごとに unk.def の文字種のテンプレートの数だけノードを
作り（`Dictionary::unk_templates`、`Node::entry` は `UNK_FLAG | テンプレートの番号`）、品詞は接続コストで決まる
（MeCab と同じ。解析の時間は約 15% 増えた。`docs/performance.md`）。`lattice.rs` はカタカナの並び全体の候補に規則を足す
（詳細は `docs/architecture.ja.md` の「未知語」、経緯は `docs/hsd-format.md` の 7 章）。

- 3 字以上の並び全体の候補は、3 字以上（`COMPOUND_MIN_CHARS`）の既知語を隙間なく並べて覆えるなら作らない（`RunCover`）。
  最初の語は並びの前から、最後の語は並びの後まで伸びてよい。候補と同じ表層の 1 語だけでは覆えたことにしない
- 最良パスに残ったカタカナの未知語（3 字以上）と同じ表層の語が辞書にあれば、その語の素性で出す
  （`dictionary_word_for_unknown`。前後の語との接続コスト + 単語コストが最小のエントリ。`word_cost` は未知語の値）
- 並び全体の候補は長さによらず作る（MeCab の `max-grouping-size` の 25 字の上限は持たない）

規則の良し悪しは、ニュースコーパスを以前の実装・MeCab と比べて、境界が食い違う最小の区間を「既知語の並び → 1 語」
「断片 → 1 語」「既知語 → 未知語を含む」などに分けて数えて決めた。しきい値を 2 字にすると人名が断片に割れ
（ドミ / ニク）、一律のコストの上乗せでは良い併合と悪い併合を分けられなかった。


### 文脈で決まる読み

同じ表層形でも文脈で読みが変わる語は、辞書のどのエントリを選んでも片方が誤読になる。
`lattice.rs` の `apply_contextual_readings()` が Viterbi の結果を見て補正する。

| 語 | 読みの分かれ方 | 判定の根拠 |
| --- | --- | --- |
| 他 | 名詞なら「ホカ」（他ならぬ、他で、他は）、接頭詞なら「タ」（他部門、他業種） | 自分の品詞（`POS_READING_OVERRIDES`） |
| 数 | 数詞・助数詞が続けば接頭辞の「スウ」（数十人、数分）、続かなければ名詞の「カズ」（目玉の数、数が多い） | 後続トークンの品詞（`apply_kazu_reading_override()`） |
| 一節 | 小数点の直後は促音化せず「イチセツ」（4.1節 →「四点一節」）、それ以外は「イッセツ」（詩の一節、第一節） | 直前が「数詞 +『点』」か（`apply_decimal_counter_override()`） |
| 得る | 動詞の連用形に付く補助動詞の終止形・連体形は「ウル」（起こり得る、あり得る）、本動詞は「エル」（利益を得る） | 品詞が非自立で、直前が動詞の連用形か（`apply_auxiliary_uru_reading()`） |
| 会社・不足 | 複合語の後ろの要素は「ガイシャ」「ブソク」（広告会社、勉強不足）、文節の頭や述語は「カイシャ」「フソク」 | 隙間なく続く前の名詞の品詞と、後ろに「する」が続くか（`lattice/rendaku.rs`） |

助詞との組み合わせを列挙する方式では「他ならぬ」や文末の「他」を取りこぼすので、
品詞を根拠にしている。複合語（他人、素数、複数、人数）は 1 トークンなので影響しない。

隣の語との並びで決まる読みは、補正の段に分けて置く。

| 段 | 対象 | 例 |
| --- | --- | --- |
| `lattice/homographs/interrogatives.rs` | 疑問の「何」。た行・だ行・な行で始まる機能語の前はナン | 何の、何でも、何という（何が・何を・何かはナニ） |
| `numeric/interrogative.rs` | 「何」に続く位と助数詞。「三」と同じ音便 | 何百=ナンビャク、何本=ナンボン、何分=ナンプン（何県・何色はナニ） |
| `lattice/homographs/function_nouns.rs` | 形式的に使う名詞と、文節の頭の「後」 | こんな風に=フウ、二人の間=アイダ、この節=セツ、ある種=シュ、一番上=ウエ、兄弟共に=トモ、後に=ノチニ、後年度=コウ |
| `lattice/idiom.rs` | 成句・決まった言い回しでだけ現れる読み | 罰が当たる=バチ、端を発する=タン、実を言うと=ジツ、品のある=ヒン、命により=メイ、対をなす=ツイ、角が立つ=カド、我を通す=ガ、体のいい=テイ、目に留まる=トマル |
| `lattice/placeholder.rs` | 伏せ字の「〇〇」 | 〇〇さん=マルマルサン（〇〇年代・二〇〇〇年は数字） |

どの規則も、同じ字で元の読みが正しい並び（強い風が吹く、間が悪い、種をまく、罰を与える、我を忘れる）を変えない
ことを、正例と負例の対で確かめる（`tests/context_reading_rules.rs`）。語の既定の読み（後=アト、我=ワレ、
留まる=トドマル など）は辞書の側で決め、規則はそこから外れる並びだけを直す。規則を足すときは、対象の字を
`anchors.rs` の錨（`HOMOGRAPH`・`IDIOM_HEAD`）に登録し、成句は `idiom.rs` の `HEADS` にも足す。

### 英字の読み

日本語文中の 1〜2 文字の英字は略語（AI, PC, VP 等）が大半で、辞書に登録された
単位読み・略称読み（A→アンペア, G→ギガ, cs→クレディスイス）はほぼ誤読になる。
`lattice.rs` の `should_trust_dict_reading()` は 1〜2 文字の英字と、読みが
カタカナでないエントリについて辞書を信用せず、綴り読み（数字直後なら単位読み）を付与する。
3 文字以上でカタカナの読みを持つ語（NASA→ナサ）は辞書を尊重する。

### 半角記号は IPAdic では未知語になる

IPAdic の `unk.def` は SYMBOL クラスの未知語を「名詞,サ変接続」として扱う。
半角カンマ `,` とアポストロフィ `'` は辞書にエントリが無いためこの規則が適用され、
読点として扱われない。その結果、直後の分割が乱れる。

```
ときなど、日々確実に前進する   → とき / など / 、 / 日々 / 確実 / に / 前進 / する
ときなど,日々確実に前進する   → とき / など / , / 日 / 々 / 確実 / に / 前進 / する
```

Style-Bert-VITS2 は読点を `,` に正規化してから解析に渡すため、この差が直接効く。
`dict/user/ascii-punctuation.csv` で `,` を「記号,読点」、`'` を「記号,一般」として
登録している。`.` `!` `?` `…` `-` は辞書にエントリがあるので対処は要らない。
