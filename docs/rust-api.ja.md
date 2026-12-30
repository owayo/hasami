# Rust から使う

日本語 | [English](rust-api.md)

hasami をライブラリとして使うときの依存の書き方、feature の選び方、主な API をまとめる。
C と Python から使うときは [C API](c-api.ja.md) と [Python API](python-api.ja.md) にある。

## ライブラリとして使う

crates.io の配布名は `hasami-nlp`。Rust からは次の指定で `hasami` として参照できる。

```toml
[dependencies]
# 解析まで（Analyzer・Dictionary・Token と sentence）。依存は memmap2 と bytemuck だけになる
hasami = { package = "hasami-nlp", version = "26", default-features = false, features = ["analyzer"] }
# 文分割（sentence）だけなら。依存は無い
# hasami = { package = "hasami-nlp", version = "26", default-features = false }
# 配布辞書をリリースから取るなら（hasami::download）
# hasami = { package = "hasami-nlp", version = "26", default-features = false, features = ["download"] }
# 辞書も作るなら（DictBuilder、MeCab 形式 CSV の読み書き）
# hasami = { package = "hasami-nlp", version = "26", default-features = false, features = ["build"] }
```

| feature | 中身 | 追加の依存 |
| --- | --- | --- |
| （なし） | 辞書の要らない文分割（`sentence`） | なし |
| `analyzer` | 解析（`Analyzer`・`Dictionary`・`Token`・品詞の正規化、辞書を埋め込む `include_hsd!`）、Rust から呼べる `hasami::ffi` | memmap2, bytemuck |
| `c-api` | C からリンクするため `hasami::ffi` の関数を固定名で公開する（`analyzer` を含む） | なし |
| `download` | リリースの配布辞書の取得（`hasami::download`。`analyzer` を含む） | ureq（rustls）, sha2, tempfile, serde, serde_json, ruzstd |
| `build` | 辞書の構築・修復・書き出し（`DictBuilder`、`write_lexicon_csv`。`analyzer` を含む） | csv, encoding_rs |
| `cli` | `hasami` コマンド（`build` と `download` を含む） | clap, indicatif, serde_json, same-file, winapi-util（Windows のみ） |

既定は `cli`（`cargo install` やこのリポジトリでのビルドで CLI が使える）。

**版の方針**: 版は `yy.m.counter` の日付版（例: `26.9.100`。リリースワークフローが年・月・月内の連番で付ける）で、
semver の互換性は表さない。API と辞書形式を固定する場合、crates.io では `version = "=<バージョン>"` を指定する。git 依存ではパッケージ名に `hasami` を使い、
`tag = "v<バージョン>"`（[Releases](https://github.com/owayo/hasami/releases) の版）か `rev` で固定する。
辞書形式を変えたときは、古い `.hsd` を読み込むと作り直しを案内するエラーになる
（`scripts/build-dict.sh` で上流から作り直す）。

## 基本

形態素解析には別途、辞書（`.hsd`）が必要。crate に辞書は含まれず、Cargo.toml に依存を追加しても CLI は入らない。
初回の解析前に CLI で推奨辞書をダウンロードし、`Analyzer::load_default()` が探す場所に配置する。
文分割だけを使う場合はこの手順を省ける。

```bash
cargo install hasami-nlp --locked
hasami dict download
hasami dict path
```

CLI の版はライブラリに合わせる。特定の版の辞書を取るときは `hasami dict download --tag v<バージョン>` を使う。
既存のファイルを直接開く場合は `Analyzer::load("path/to/dictionary.hsd")` でパスを指定する。

```rust
use hasami::Analyzer;

let mut analyzer = Analyzer::load_default()?;
let tokens = analyzer.tokenize("東京都に住んでいる");

for token in &tokens {
    println!("{}\t{}\t{}", token.surface, token.pos, token.reading);
}

// 活用型・活用形（活用しない語・未知語は空文字列）
let tokens = analyzer.tokenize("読み込み、");
println!("{} {}", tokens[0].conj_type, tokens[0].conj_form); // 五段・マ行 連用形

// バッチ処理
let results = analyzer.tokenize_batch(&["文1", "文2", "文3"]);
```

`tokenize` は辞書に不正な参照を見つけると panic する（`hasami info --verify` で検証済みの辞書では起きない）。
検証していない辞書を扱うときは、エラーを返す `try_tokenize` を使う。

```rust
match analyzer.try_tokenize("東京都に住んでいる") {
    Ok(tokens) => { /* ... */ }
    Err(e) => eprintln!("壊れた辞書: {e}"),
}
```

`Token` のフィールドは `surface`・`start`・`end`（入力のバイト位置）・`pos`（品詞 4 階層）・`conj_type`・`conj_form`・
`base_form`・`reading`・`pronunciation`・`word_cost`・`is_known`。

`is_known=false` は未知語のほか、規則で数詞・単位の素性を合成した結果も表す。
明確な面積構文のカタカナ数量では、数詞の原形は検証したASCII整数、単位の原形は「平方メートル」とし、
表層形・UTF-8範囲は元入力を保持する。適用範囲とコストの扱いは [解析の仕組み](architecture.ja.md#読みと字幅) を参照。

開いたファイルから辞書を mmap するには `Dictionary::from_file(&file)` を使う。辞書の使用中にパスを新しいファイルへ差し替えても、開いた辞書は元の内容を参照する。
辞書は mmap で読み込むので、読み込み中の辞書ファイルを書き換えたり切り詰めたりしてはいけない。
辞書を差し替えるときは別名で書いてから rename する（`hasami build` / `merge` / `repair` の出力はそうしている）。

`Dictionary::for_each_surface(|surface| { ... })` は各表層形を一度ずつ `&str` で渡し、
成功時に件数を返す。順序は不定で、途中で壊れた辞書に当たると、それまでの語を渡した時点でエラーを返す。
全表層形をバイト順の `Vec<String>` で受け取るには `Dictionary::surfaces()` を使う。

## 単一数量と識別子の文字列正規化

前処理で単一の数量・識別子と判定した区間は、`Analyzer` の次の API で正規化できる。
`32bit` などの単一数量や、区間全体の ID を渡す。
辞書と既存の数詞・単位・字母読みを使い、モデルは読み込まない。
両メソッドは `Result<Option<String>, DictError>` を返す。
`None` は採用する正規化結果がないことを示し、入力や辞書の読みの正誤を判定する値ではない。

| メソッド | `Some` の内容 | `None` のとき |
| --- | --- | --- |
| `quantity_pronunciation(input)` | 全体を認可された数詞と単位・助数詞として解析できた数量の発音 | 全体が 1 既知語として選ばれた場合や、数量・境界・読みが対象外なら利用側の既存処理へ戻す |
| `normalize_identifier(input)` | 全体が辞書にある ASCII 英数字 ID は原文。限定した未知 ID は字母・単桁読み | 未知の大小文字混在・ピリオド付き・短い ID、独自読みを持つ英字語幹などは利用側の既存処理へ戻す |

利用側で数量の判定を先に行う。数量区間の `None` は既存の数量処理へ戻し、識別子として再分類しない。
識別子 API の `Some` は原文・カタカナのどちらも再び数値変換せず保持する。
全体が既知の ID は長さや大小文字の制限より先に保護され、登録済みの独自読みを以後の解析に渡せる。
`Some` の原文保持は、その登録の発音を検証したという意味ではない。

```rust
fn normalize_scalar(
    analyzer: &mut hasami::Analyzer,
    input: &str,
    is_quantity: bool,
) -> Result<Option<String>, hasami::DictError> {
    if is_quantity {
        return analyzer.quantity_pronunciation(input);
    }
    analyzer.normalize_identifier(input)
}
```

未知 ID の字母読みは、英大文字で始まり数字を含む 5 文字以上の ASCII 英大文字・数字と、
内部で連続しない `-`・`_` に限定する。
数字を 1 桁ずつ読み、区切り記号は読みへ足さない。既存の識別子境界と既知語幹の保護条件も満たす必要がある。
選択済みの既知語幹が字母と各桁だけを読む場合は、その日本語・英語の数字音を保つ。
語の展開形や数の位取りを含む独自読みを字母読みとして認可しない。
たとえば、全体が既知の `C3PO` は `Some("C3PO")`、条件を満たす未知の `ZX1B-90Q` は字母・単桁読み、
未知の `GPT-5.02` は `None` となる。`None` への数値変換や小数点・先頭ゼロの保持は利用側が行う。

呼出側が数字だけの識別子と判断した区間では、ASCII の郵便形（3桁-4桁）と、
先頭が `0`・全10桁または11桁の限定した電話形（先頭2〜5桁-中間1〜4桁-末尾4桁）も単桁読みへ写せる。
入力の意味が電話番号・郵便番号であるとは推定しない。日付・範囲・ISBN などは対象外とする。
この明示的な API 呼出しは、通常の `tokenize` の識別子解釈を変更しない。

追加単位 `bit`・`mph`・`kcal`・`kcal/h`・`km2`・`km/h`・`m/s` の数量合成は半角の数値・単位綴りに限定する。
`mg/dL` は単位全体の綴りと境界を検証して合成する。`dL` 単独の読みを追加するものではない。
単一数量の検証では、標準の発音を持つ ASCII 単位の原形が大文字小文字だけ異なる場合も扱う。
既存の全角単位の読み補完は従来の境界規則に従う。
識別子の文字列変換は `normalize_identifier` を明示的に呼び出した区間へ適用する。

### 全文の文脈で数量の範囲を確認する

`Analyzer::quantity_spans(input)` は全文を一度解析し、選択された数詞と単位の発音を
既存の数量検証で確認できた範囲を `Result<Vec<QuantitySpan>, DictError>` で返す。
`QuantitySpan` の `start`・`end` は元入力全体のUTF-8バイト位置（末尾は含まない）、
`pronunciation` は選択済みの発音である。入力や通常のトークンは変更しない。

単独の区間では別の既知語が勝つ場合も、全文の選択に従って判定できる。
数詞と単位の間に空白がある組、先頭ゼロの数字列、負数、識別子内部、既知の一語や
その一部分、共通規則と読みが合わない組は返さない。空の結果は意味の否定ではない。
全文の数値構文候補と先頭・末尾が一致することも検証し、非標準の小数や識別子の末尾だけを認可しない。
たとえば `2cm³` の `2cm` や `2kgＸ` の `2kg` は返さない。
数詞に挟まれた「点」は小数点として扱うため、`3点12本` から `3点` と `12本` を個別に取り出すこともない。
空白で分けた `3点 12本` ではそれぞれを検証する。

利用側は範囲全体を扱い、部分的な助数詞の一致へ切り詰めない。
数値表記を保存する用途では、認可された元の数字と単位をそのまま保持できる。
発音文字列へ置き換える場合の隣接語の選択や下流の韻律は、別途検証する。

`Analyzer::known_word_spans(input)` は全文で選ばれた既知語の範囲を
`Result<Vec<std::ops::Range<usize>>, DictError>` で返す。
位置は元入力全体のUTF-8バイト位置で、末尾は含まない。未知語は返さない。
利用側は、部分的な数量・識別子の変換がより長い既知語を切らないために使える。
既知であることは読みの正しさを保証しないため、発音の認可や数量の意味判定には使わない。

### 実際に補正した発音を元入力の範囲で受け取る

`Analyzer::contextual_reading_spans(input)` は、通常の解析と同じ判断で発音を補正した箇所を
`Result<Vec<ContextualReadingSpan>, DictError>` で返す。`start`・`end` は元入力全体の
UTF-8バイト位置（末尾は含まない）、`pronunciation` は補正後の発音で、モデルは不要。

「値」の補正では、既知の一般名詞の読み・発音がともに「ネ」のとき、限定した数学・設定構文で
両方を「アタイ」にする補正を扱う。「式＋自体＋が＋値＋を＋返す」、
「とり＋うる＋最大＋の＋値」、「最も＋頻度＋が＋高い＋値＋です」も、
標準の既知語・活用と、構文全体の隣接を確認して認定する。
単独の「最大」「高い値」や、離れた場所の「頻度」から読みを決める規則ではない。

この「値」の規則では固有名詞、未知語、独自の読み、すでに「アタイ」の語は変更せず、
認定した識別子の内部や保護範囲との重なりを除外する。
構文の途中の空白や引用符を消して語をつながず、引用符だけを読みの根拠にもしない。
補正では対象の読み・発音だけを変え、位置・表層・品詞・原形・コストなどを保つ。
返す範囲は実際の補正と対応し、未補正の語のかな化や、全文の読みの正しさを保証する照会ではない。

「震度7」は、標準の既知語が連続する「を観測した」「を記録した」と前後の文法境界を確認できる場合に、
既選択の「シンドセブン」を「シンドナナ」へ補正し、その範囲を返す。「最大」の前接も認める。
品詞・原形・位置・コスト・既知未知は保ち、引用・括弧の内側、題名・作品名などのラベル、
識別子や独自の素性は対象にしない。裸の「震度7」や名称の候補を一律に読み替えるものではない。
通常の解析と同じ補正を返し、単独の既知語を数量として認定する照会ではない。

利用側が文字列へ投影するときは、ほかの編集と同じ元入力の座標で置換する。
投影後の文字列を再解析した場合の表層・品詞・位置や、下流の韻律は別途検証する。

## 辞書の既定の場所

`Analyzer::load_default()` は次の順に辞書を探す。見つからなければ探した場所を持つ `DictError::NotFound` を返すので、
辞書なしでも動く利用者はこのエラーのときだけ辞書なしに切り替えればよい。

1. 環境変数 `HASAMI_DICT`（辞書ファイルのパス）
2. 置き場所（`hasami::analyzer::data_dir()`。`HASAMI_DATA_DIR` → `$XDG_DATA_HOME/hasami/` → `%LOCALAPPDATA%\hasami\`
   （Windows）→ `~/.local/share/hasami/`）の `*.hsd`。複数あれば `ipadic-neologd-sudachi.hsd` → `ipadic-neologd.hsd` →
   `ipadic.hsd` → そのほかの名前順（`hasami::analyzer::preferred_dict_in(dir)`）

```rust
let mut analyzer = match hasami::Analyzer::load_default() {
    Ok(a) => Some(a),
    Err(hasami::DictError::NotFound(_)) => None, // 辞書なしで動く
    Err(e) => return Err(e.into()),
};
```

置き場所の規則を写さずに済むよう、`data_dir()` を公開している（辞書を取得するツールは、ここに置けば
`hasami tokenize` や `load_default` がそのまま見つける）。

## 配布辞書を取得する（`download` feature）

`hasami::download` は `hasami dict download` と同じ手順で、リリースの配布辞書を取得して置き場所に置く
（目録の大きさと SHA-256、辞書として読めることを確かめてから、一時ファイルを rename して置く）。

```rust
use hasami::download::{self, DownloadOptions};

// この版（hasami の Cargo.toml の version）のリリースの目録から推奨辞書を取る
let catalog = download::catalog(download::CURRENT_TAG)?;
catalog.check_format()?; // この hasami が読める形式か
let dict = catalog.find(download::RECOMMENDED).expect("推奨辞書は目録にある");
let dir = hasami::analyzer::data_dir().expect("置き場所が決まる");
let mut progress = |received: u64, total: u64| eprint!("\r{received} / {total}");
let options = DownloadOptions {
    progress: Some(&mut progress),
    ..DownloadOptions::default()
};
let outcome = download::download(dict, &dir, options)?; // 正しいファイルがあれば通信しない
let analyzer = hasami::Analyzer::load(outcome.path())?;
```

圧縮版が HTTP 404 の場合は、同じ取得元の非圧縮版 `.hsd` に切り替える。ほかの HTTP エラー、接続失敗、
大きさ・SHA-256 の不一致、展開失敗では切り替えない。切り替え時の `progress` は、受信量 0 と非圧縮版の
全体量で始め直す。

プロキシや User-Agent を指定する場合は `Client` を作る。設定は目録と辞書の両方に適用される。
`ProxySetting::Env`（既定）は環境変数に従い、`None` は環境変数によらずプロキシを無効にする。
`Url("http://proxy.example.com:8080")` は指定した HTTP / HTTPS プロキシを使い、`NO_PROXY` も参照しない。
User-Agent は省略すると `hasami/<バージョン>`、空文字列なら送らない。TLS の検証には OS の証明書ストアを使う。

```rust
use hasami::download::{Client, HttpOptions, ProxySetting, DownloadEvent};

let client = Client::new(HttpOptions {
    proxy: ProxySetting::None,
    user_agent: Some("my-app/1.0"),
})?;
let base = "https://mirror.example.com/hasami";
let catalog = client.catalog_from(base)?; // タグ指定なら client.catalog(tag)
catalog.check_format()?;
let dict = catalog.find("ipadic").expect("目録にある辞書");
let outcome = client.download_with_events(dict, &dir, DownloadOptions {
    base_url: Some(base),
    ..DownloadOptions::default()
}, &mut |event| {
    if let DownloadEvent::UncompressedFallback { uncompressed_url, .. } = event {
        eprintln!("圧縮版がないため {uncompressed_url} を取得します");
    }
})?;
```

通知は非圧縮版を要求する前に呼ばれるため、その取得に失敗した場合も切り替えを把握できる。
通知が不要なら `client.download(dict, &dir, options)` を使う。既存の関数と `DownloadOptions`・`Outcome` は
そのまま使える。

`DistributedDict.file` は取得元の添付名です。たとえば `ipadic-<バージョン>.hsd` を取得すると、`dict.local_file()` は `ipadic.hsd` を返します。実際の保存場所は `Outcome::path()` で確認できます。圧縮版の取得や手元の辞書のインストールでも保存名は同じです。

大きさと SHA-256 を自分のソースに固定するなら、目録を取らずに `DistributedDict` を組み立てて渡す
（取得元を信用しきらずに使える。圧縮版も固定するなら `compressed` を埋める）。次の例は旧形式のタグを参照する。版付きのリリースでは `dict.file` に `ipadic-<バージョン>.hsd` を指定する。

```rust
let dict = download::DistributedDict::new(
    "ipadic",
    18_125_804,
    "e917bcdcdb45893fb4dd9b2de88ccb11dba2ecad2471dd0f62bd674a7f89ed73",
);
let base = download::release_url("v26.9.103");
let options = DownloadOptions {
    base_url: Some(&base), // 省くと、この hasami と同じ版のリリース
    ..DownloadOptions::default()
};
download::download(&dict, &dir, options)?;
```

- `download::verify(path, &dict)` は置き場所のファイルを大きさと SHA-256 で確かめる（通信しない）
- `download::install(file, Some(&dict), &dir, force)` は手元のファイル（`.hsd` / `.hsd.zst`）を確かめて置く
- `download::catalog_from(url)` はミラー（`<url>/dictionaries.json`）の目録を取る
- 依存は ureq（TLS は rustls で、証明書は OS の証明書ストアで検証する）、sha2、tempfile、serde、ruzstd（zstd の展開。
  C のライブラリを使わない）。解析だけを使うなら `download` は入れない

## 実行ファイルに辞書を埋め込む

辞書を実行ファイルに埋め込むと、インストールだけで解析できる。`hasami::include_hsd!` で埋め込み、
`Dictionary::from_static` で読む。埋め込んだバイト列を複製せずに参照するので、`Dictionary::load`（mmap）と同じく
解析で触れたページだけが読み込まれ、ヒープに辞書の複製を持たない。

```rust
use hasami::{Analyzer, Dictionary};

// パスはこのファイルからの相対パス（include_bytes! と同じ）
static IPADIC: &[u8] = hasami::include_hsd!("../dict/ipadic.hsd");

let dict = Dictionary::from_static(IPADIC)?;
let mut analyzer = Analyzer::from_dict(dict);
```

- `from_static` は、バイト列の先頭が 8 バイト境界にあることを求める。`include_bytes!` だけでは境界がそろわない
  （そろうかどうかはビルドごとに変わる）。境界になければ、複製に切り替えずに `DictError::Invalid` を返す
- `include_hsd!` は 64 バイト境界（キャッシュライン）にそろえる。セクションはファイルの先頭から 64 の倍数の位置に
  あるので、mmap した辞書と同じくセクションもキャッシュラインの境界に乗る
- `include_hsd!` は呼び出すたびに別の静的領域になる。同じ辞書は 1 か所の `static` に置いて使い回す
- `from_bytes` は、どんなバイト列でも 8 バイト境界の所有バッファに複製して読む（`'static` でないバイト列向け）
- 最初の解析で辞書のページを読み込む待ちを先に払うなら、`analyzer.prewarm()` を呼ぶ

IPAdic（18MB）を埋め込んだ CLI で小さな文書を解析すると、`from_bytes` に比べて起動が約 6ms 速く、
最大 RSS が約 31MB 少ない（mmap の `load` と同じ。高負荷のマシンでの 60 回の中央値）。

マクロを使わずに書くなら、境界をそろえたラッパーに入れる（最低 8。`include_hsd!` と同じ 64 にしておく）。

```rust
#[repr(C, align(64))]
struct Aligned<T: ?Sized>(T);

static IPADIC: &Aligned<[u8]> = &Aligned(*include_bytes!("../dict/ipadic.hsd"));

let dict = hasami::Dictionary::from_static(&IPADIC.0)?;
```

## 文分割（辞書不要）

`hasami::sentence` は辞書をロードせずに日本語の文境界を求める（feature なしで使え、依存も無い）。
括弧の対応を取ってから括弧の内側の文末記号を無視し、`Yahoo!ニュース`・`モーニング娘。`・`Hey!Say!JUMP` のように
文末記号を含む語（推奨辞書から抽出した約 1.9 万語の例外表）の内側では切らない。URL の `?` や `!important`、
直前が英数字で直後が数字の全角ピリオド（`３．１４`・`第３．２節`・`Ｎｏ．１`・`Ｖｏｌ．６`）でも切らない
（`．` を句点に使う文書で、英字で終わる文の次の文が数字で始まる `…ＡＰＩ．１つ目は…` はつながる）。

例外表の語は、次のように普通の文と取り違えないよう照合する（規則の全体は `src/sentence/mod.rs` の冒頭）。

- 語の末尾の文末記号は、直後が続きの語（助詞と `から まで より って など だけ しか さえ くらい ぐらい ほど`）で
  始まるときだけ守る。`もう もし もちろん とにかく やはり しかし` など文頭に立つ語で始まるなら切る。
  `寒いね。` `好きだ。` のように普通の文末と同じ形で終わる語の後ろでは、`でも では とはいえ だけど` も文頭の語とみなす
  （`高すぎ。でも買った。` `好きなのはモーニング娘。もう一度言う。` は 2 文、`Yahoo!では…` は 1 文）
- 語の途中から一致したものは数えない（`食べる。` の中の `べる。`、`主流。` の中の `流。`）
- 全角の英数字・記号は半角に畳んで比べる（`Yahoo！ニュース`・`Ｙａｈｏｏ！ニュース` も守る）

例外表の索引はビルド時に作って埋め込むので、`Splitter::new` の初回と最初の分割は 1ms 未満で済む。表の版は
`sentence::BUILTIN_EXCEPTIONS_VERSION`（`語の数-語のハッシュ`）で分かる。文末記号・括弧の判定は
`is_sentence_ender`・`closing_bracket`・`is_closing_bracket`・`ascii_run_is_ender` で分割と同じ基準のまま使える。

```rust
use hasami::sentence::{self, LineBreaks, SplitOptions};

let text = "「うまく行くかな？」と思った。Yahoo!ニュースを見た。";
let sentences: Vec<&str> = sentence::split(text, &SplitOptions::default())
    .into_iter()
    .map(|s| &text[s.range])
    .collect();
assert_eq!(sentences, ["「うまく行くかな？」と思った。", "Yahoo!ニュースを見た。"]);

// 改行で区切る・例外語を足す。繰り返し使うなら Splitter を作って使い回す
let options = SplitOptions {
    line_breaks: LineBreaks::Split,
    extra_exceptions: &["ヤッター!マン"],
    ..SplitOptions::default()
};
let splitter = sentence::Splitter::new(&options);

// 改行の字を取り除いた解析用のテキストを、元の改行の位置（バイト位置）で区切る
let text = "一行目の途中で折り返して続く文。二文目";
let breaks = ["一行目の途中で折り返して".len()];
let sentences = sentence::Splitter::default().split_with_breaks(text, &breaks);
```

一文の長さを測るときのように、括弧の中の文も分けたいときは `Splitter::split_fragments` を使う。
`split` の文を、括弧の内側で文末として働く文末記号の後ろでさらに区切った断片を返す。

- 断片は文の境界をまたがない。括弧の内側に文末記号のない文（`embedded_enders` が偽の文）は、そのまま 1 つの断片になる
- どの記号が文末として働くか（例外表の語・URL の `?`・小数点）、改行（括弧の内側では区切らない）、前後の空白は `split` と同じ。
  語の末尾の文末記号の直後が閉じ括弧なら、`split` の `embedded_enders` と同じく文末として働く
  （`「モーニング娘。」が好きだ。` は `「モーニング娘。」` / `が好きだ。`）
- 文末記号に隙間なく続く閉じ括弧と文末記号は前の断片に含める（`明日は行く。」` / `と言った。`、`「はい。」。` は 1 つの断片）。
  文末記号と閉じ括弧だけの区間も、同じ文の前の断片に含める
- 改行の位置を別に渡すなら `split_fragments_with_breaks`。断片の `embedded_enders` は常に偽

```rust
let text = "彼は「今日は休む。明日は行く。」と言った。";
let fragments: Vec<&str> = sentence::Splitter::default()
    .split_fragments(text)
    .into_iter()
    .map(|s| &text[s.range])
    .collect();
assert_eq!(fragments, ["彼は「今日は休む。", "明日は行く。」", "と言った。"]);
```

形態素解析の前分割は、ラティスを小さく保つために `Splitter::chunk_ends` で区切りの候補を求める。
括弧の対応を見ず、閉じ括弧は次の区間に入れ、改行でも区切り、空白は除かない。
`Analyzer` は例外表にない語でも、同じ行の中で辞書の表層形が文末をまたぐときは、そこで前分割しない。
たとえば独自辞書に「甲!乙」を登録すれば、`tokenize` で「甲!乙」全体が候補になる。

文ごとにトークン列が欲しいときは `Analyzer::tokenize_sentences` を使う（トークンの位置は入力全体のバイト位置）。
この関数は先に辞書を使わずに文を分ける。文の境界でも「甲!乙」を保護するには、
`SplitOptions::extra_exceptions` に「甲!乙」を渡す。追加例外は各文の前分割にも適用される。

```rust
for (sentence, tokens) in analyzer.tokenize_sentences(text, &SplitOptions::default()) {
    println!("{}: {} tokens", &text[sentence.range.clone()], tokens.len());
}
```

## IME 向けの語形判定と読みの比較

`analyzer` feature では、`hasami::ime` と `hasami::kana` も使える。
`Analyzer::try_classify_term` は、既知の単語・名詞の複合語・数量・句・未知語を含む語を
`TermShape` で区別し、解析結果と全文を覆ったかを `TermReport` で返す。品詞の判定は IPAdic 形式が前提。

```rust
use hasami::{Analyzer, ime::TermShape};

let mut analyzer = Analyzer::load("dict/ipadic.hsd")?;
let report = analyzer.try_classify_term("猫")?;
assert!(report.covers_input);
assert_eq!(report.shape, TermShape::KnownWord);
```

空の入力や、解析結果が空白などを取りこぼした入力は `Other` になる。数量・依存語の判定は
未知語の判定より先に行う。`Token::is_dependent` は助詞・助動詞・非自立語・活用語の接尾辞、
`Token::is_content_word` は依存語を除いた名詞・動詞・形容詞・副詞を調べる。
後者だけでは辞書由来か分からないため、必要なら `is_known` も確認する。
この分類は自動登録の許可判定ではない。登録するかは呼び出し側で決める。

`kana::reading_key` は、ひらがな・半角カナを全角カタカナへそろえ、結合濁点と半濁点を合成し、
全角 ASCII と全角空白の字幅をそろえる。長音・小書き仮名・英字の大小・数字の読みは区別する。
`kana::to_katakana` と `kana::to_hiragana` は 1 文字ずつ変換する。

```rust
use hasami::kana::reading_key;
assert_eq!(reading_key("がっこう"), reading_key("ｶﾞｯｺｳ"));
assert_ne!(reading_key("コー"), reading_key("コウ"));
```

## 品詞の正規化・否定・モーラ数

`Token::coarse_pos` は、辞書の品詞体系（IPAdic 系・UniDic 系）の違いを吸収した粗い品詞 `CoarsePos` を返す。
辞書を替えても同じ判定ができるように、次の違いをそろえている。

- 「の」は IPAdic の `助詞,連体化` と `助詞,格助詞`、UniDic の `助詞,格助詞` のどれでも `CaseParticle`。
  「行くのが」の「の」は `FormalNoun`
- 形式名詞（こと・もの・わけ）は `FormalNoun`。UniDic は普通名詞と区別しないので、仮名書きの形式名詞を表層形で拾う
- 受け身・使役の「れる」「せる」（IPAdic では `動詞,接尾`）と、助動詞の語幹「そう」「よう」「みたい」は `AuxVerb`
- 記号は句点（。！？!? など）・読点（、，,）・開き括弧・閉じ括弧・そのほかを区別する。辞書によって品詞が違う
  半角の `(` `!` `,` や全角の `！` も、表層形で見分けて同じ値にする
- 数に付く単位の記号（`%` `％` `‰` `℃` `℉` `°` と CJK 互換文字の単位 `㎏` `㎞` `㌢` `㍍` など）は、記号の語・未知語でも
  `NounSuffix`（全角の「％」と同じ）

`Token::is_negation` は否定の形態素か（助動詞「ない」「ぬ」「ん」「ず」、形容詞「ない」）を原形で判定する。
`Token::mora_count` は発音（仮名が無ければ読み）からモーラ数を数える。拗音の小書き文字は直前の仮名と合わせて
1 モーラ、促音・撥音・長音は 1 モーラ。半角カナも同じ基準で数え、結合濁点・半濁点は独立した
モーラにしない（`ｳﾞｨｰﾅｽ` は 4 モーラ）。

`analyzer::format_mecab` / `push_mecab` は、品詞 4 項目・活用型・活用形・原形・読み・発音の
9 項目を固定位置で出す。空の素性は `*`。以前の活用を省いた 7 項目形式から読みの列位置が変わった。

```rust
use hasami::CoarsePos;

let tokens = analyzer.tokenize("運用コストの削減の実現");
let chained = tokens
    .iter()
    .filter(|t| &*t.surface == "の" && t.coarse_pos() == CoarsePos::CaseParticle)
    .count();
assert_eq!(chained, 2);

let tokens = analyzer.tokenize("行かないわけではない");
assert_eq!(tokens.iter().filter(|t| t.is_negation()).count(), 2);

let morae: usize = analyzer.tokenize("東京に行った").iter().map(|t| t.mora_count()).sum();
assert_eq!(morae, 8); // トーキョー ニ イッ タ
```

辞書の品詞に従うので、そろわない違いもある（「しか」は IPAdic では係助詞、UniDic では副助詞など）。

## 並行解析（Rust マルチスレッド）

`Analyzer` は `Clone` を実装しており、辞書（mmap）を `Arc` で共有しつつ各クローンが独自のラティスワークスペースを持ちます。複数スレッドで並列解析する際、辞書はゼロコピー共有・ワークスペースのみ独立になります。

```rust
use hasami::Analyzer;

let analyzer = Analyzer::load("dict/ipadic-neologd.hsd")?;
analyzer.prewarm(); // 解析で触れる辞書のページを先に読み込み、初回の待ちを避ける

let inputs: Vec<&str> = vec!["文1", "文2", "文3", "文4"];
let results: Vec<Vec<_>> = std::thread::scope(|s| {
    inputs
        .iter()
        .map(|input| {
            let mut worker = analyzer.clone(); // 辞書共有・ワークスペース新規
            s.spawn(move || worker.tokenize(input))
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect()
});
```
