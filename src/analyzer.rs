//! アナライザー - 形態素解析の高レベルAPI

use crate::hsd::{DictError, Dictionary};
use crate::lattice::{ContextualReadingContext, LatticeWorkspace, Token};
use crate::sentence::{Sentence, SplitOptions, Splitter, is_sentence_ender};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

mod contextual_readings;
#[cfg(test)]
mod gating_tests;
mod literal_identifier;
mod quantity_spans;

pub use contextual_readings::ContextualReadingSpan;
pub use quantity_spans::QuantitySpan;

/// 既定の辞書のパスを指す環境変数
pub const DICT_ENV: &str = "HASAMI_DICT";

/// 辞書の置き場所（ディレクトリ）を指す環境変数。[`data_dir`] が最初に見る
pub const DATA_DIR_ENV: &str = "HASAMI_DATA_DIR";

/// 配布辞書の名前（推奨順。ファイル名は `<名前>.hsd`）。置き場所に複数あれば、既定の探索はこの順に選ぶ
pub const DISTRIBUTED_DICTS: [&str; 3] = ["ipadic-neologd-sudachi", "ipadic-neologd", "ipadic"];

/// 形態素解析器
///
/// # 並行解析
/// `Analyzer` は `Clone` を実装しており、辞書（mmap）を共有しつつ
/// 各クローンが独自のラティスワークスペースを持つ。
/// 複数スレッドで並行に解析する場合は、ワーカーごとに `analyzer.clone()` する。
///
/// ```ignore
/// let analyzer = Analyzer::load("dict.hsd")?;
/// std::thread::scope(|s| {
///     for input in inputs.chunks(100) {
///         let mut worker = analyzer.clone();
///         s.spawn(move || {
///             for text in input {
///                 let _tokens = worker.tokenize(text);
///             }
///         });
///     }
/// });
/// ```
///
/// # 辞書ファイルの扱い
/// 辞書は mmap で読み込む。読み込み中の辞書ファイルを書き換えたり切り詰めたりしてはいけない
/// （未定義動作になりうる）。辞書を更新するときは別名で書いてから rename で差し替える
/// （`hasami build` / `merge` / `repair` の出力はそうしている）。
pub struct Analyzer {
    dict: Arc<Dictionary>,
    workspace: LatticeWorkspace,
    /// 解析の前分割（ラティスを小さく保つための区切り）に使う文分割器
    splitter: Splitter,
    /// 前分割の区切りの列（解析のたびに確保し直さない）
    chunk_ends: Vec<usize>,
}

impl Clone for Analyzer {
    /// 辞書を共有しつつ、新しいワークスペースを持つアナライザーを生成
    ///
    /// 辞書は `Arc` 共有のためゼロコピー。ワークスペースのみ新規確保される。
    fn clone(&self) -> Self {
        Analyzer {
            dict: Arc::clone(&self.dict),
            workspace: LatticeWorkspace::new(),
            splitter: self.splitter.clone(),
            chunk_ends: Vec::new(),
        }
    }
}

impl Analyzer {
    /// .hsd 辞書ファイルからアナライザーを生成
    pub fn load<P: AsRef<Path>>(dict_path: P) -> Result<Self, DictError> {
        Ok(Self::from_dict(Dictionary::load(dict_path)?))
    }

    /// 既定の場所の辞書を探して読み込む（探す順は [`default_dict_path`]）
    ///
    /// 見つからなければ [`DictError::NotFound`] を返す（探した場所を持つ）。辞書が無くても動く
    /// 利用者は、このエラーのときだけ辞書なしに切り替えればよい。
    pub fn load_default() -> Result<Self, DictError> {
        Self::load(default_dict_path()?)
    }

    /// 辞書から生成（`DictBuilder::build` で作ったメモリ上の辞書など）
    pub fn from_dict(dict: Dictionary) -> Self {
        Self::from_shared(Arc::new(dict))
    }

    /// 共有の辞書から生成
    pub fn from_shared(dict: Arc<Dictionary>) -> Self {
        Analyzer {
            dict,
            workspace: LatticeWorkspace::new(),
            splitter: Splitter::default(),
            chunk_ends: Vec::new(),
        }
    }

    /// 使っている辞書
    pub fn dictionary(&self) -> &Arc<Dictionary> {
        &self.dict
    }

    /// 解析で最初に触れる辞書のページを先に読み込む
    ///
    /// mmap した辞書は触れたページから読み込まれるので、起動直後の最初の解析が遅くなる。
    /// 待ち時間を先に払っておきたいとき（サーバーの起動時など）に呼ぶ。
    pub fn prewarm(&self) {
        self.dict.prewarm();
    }

    /// テキストを形態素解析（文分割で高速化）
    ///
    /// # Panics
    /// 辞書に不正な参照を見つけたとき（壊れた辞書）。`hasami info --verify` で検証済みの辞書では
    /// 起きない。検証していない辞書を扱うなら [`Analyzer::try_tokenize`] を使う。
    pub fn tokenize(&mut self, input: &str) -> Vec<Token> {
        self.try_tokenize(input)
            .unwrap_or_else(|e| panic!("hasami: {e}"))
    }

    /// テキストを形態素解析する。辞書に不正な参照を見つけたらエラーを返す
    pub fn try_tokenize(&mut self, input: &str) -> Result<Vec<Token>, DictError> {
        let mut tokens = Vec::with_capacity(input.len() / 3);
        let plan = crate::numeric::AsciiPlan::with_dictionary(input, 0, &self.dict)?;
        let mut context = ContextualReadingContext::new(input, 0, None);
        self.tokenize_chunks(input, 0, &mut tokens, (&plan, &mut 0), &mut context, None)?;
        Ok(tokens)
    }

    /// 共通の文脈判断で、発音を実際に補正した箇所を返す。
    ///
    /// 位置は入力全体のUTF-8バイト位置。全文を一度だけ通常と同じ経路で解析し、
    /// 同じ補正点で範囲と補正後の発音を集める。適用範囲はそれぞれの構文規則に従う。
    /// 有限な数学・設定構文の「値」、明確な段位構文での一般名詞候補の選択、
    /// 明示姓ラベルで数詞と「段」を実姓候補へ結合して発音が変わった箇所と、
    /// 引用・括弧の外の明確な測定構文で「震度7」を「シンドナナ」へ補正した箇所を扱う。
    /// 標準の月に直結した初日を「ツイタチ」へ合成した日部分の範囲も含む。
    /// 任意の固有名詞や独自読みを変換する照会ではない。
    /// すでに同じ発音の語、未補正の語、保護範囲は含めない。
    /// 未補正のトークンを保持・かな化するための照会ではない。モデルは不要。
    /// 辞書の不正な参照は[`Analyzer::try_tokenize`]と同じエラーを返す。
    pub fn contextual_reading_spans(
        &mut self,
        input: &str,
    ) -> Result<Vec<ContextualReadingSpan>, DictError> {
        let mut tokens = Vec::with_capacity(input.len() / 3);
        let mut spans = Vec::new();
        let plan = crate::numeric::AsciiPlan::with_dictionary(input, 0, &self.dict)?;
        let mut context = ContextualReadingContext::new(input, 0, Some(&mut spans));
        self.tokenize_chunks(input, 0, &mut tokens, (&plan, &mut 0), &mut context, None)?;
        // 判定ごとの収集順は別でも、公開照会は元入力の座標順に返す。
        // 各補正の対象語は互いに異なり、同一トークンを二度記録しない。
        spans.sort_unstable_by_key(|span| (span.start, span.end));
        Ok(spans)
    }

    /// 明示された単一数量を共通の数詞・助数詞規則で読み、発音を返す。
    /// 識別子、既知の一語、認可できない選択済みの読みはNoneにする。
    pub fn quantity_pronunciation(&mut self, input: &str) -> Result<Option<String>, DictError> {
        if input.is_empty() || input.trim() != input || input.chars().any(char::is_whitespace) {
            return Ok(None);
        }
        let tokens = self.try_tokenize(input)?;
        Ok(crate::numeric::units::quantity_pronunciation(
            input, &tokens,
        ))
    }

    /// 全文の選択済み解析から、共通規則で発音を確認できる数量の範囲を返す。
    ///
    /// 位置は入力全体のUTF-8バイト位置。全文を一度だけ解析し、連続する数詞と単位の
    /// 選択を使う。既知の一語、語の一部分、空白を挟む組、先頭ゼロ、負数、識別子内部は
    /// 認可しない。既定の解析結果や入力は変更しない。
    /// 暦日として合成した初日は含めず、[`Self::contextual_reading_spans`]で返す。
    pub fn quantity_spans(&mut self, input: &str) -> Result<Vec<QuantitySpan>, DictError> {
        let tokens = self.try_tokenize(input)?;
        Ok(quantity_spans::collect(input, &tokens))
    }

    /// 全文の選択済み既知トークンのUTF-8バイト範囲を返す。モデルは不要。
    ///
    /// 辞書の全候補ではなく、通常の解析結果のis_knownを使う。入力や既定の解析結果は
    /// 変更しない。各範囲は入力全体を参照する。語の意味や明示読みの正当性は保証しない。
    pub fn known_word_spans(
        &mut self,
        input: &str,
    ) -> Result<Vec<std::ops::Range<usize>>, DictError> {
        Ok(self
            .try_tokenize(input)?
            .into_iter()
            .filter(|token| token.is_known)
            .map(|token| token.start..token.end)
            .collect())
    }

    /// 明示されたASCII識別子を、数量変換前に保護・正規化する。
    ///
    /// 辞書に全体があれば原文を返す。限定した未知の大文字IDとASCII郵便・電話形には字母・単桁読みを
    /// 返し、それ以外はNoneを返す。Someは正規化済み文字列であり、常に発音ではない。
    /// 既定の解析結果は変更しない。呼出側では単一数量の判定を先に行う。
    pub fn normalize_identifier(&mut self, input: &str) -> Result<Option<String>, DictError> {
        literal_identifier::normalize(self, input)
    }

    /// 前分割の候補のうち、辞書語がまたぐ文末だけを取り除く。
    /// 改行と入力末は必ず残し、辞書を引く範囲も行末までに限る。
    fn protect_dictionary_words(&mut self, input: &str) -> Result<(), DictError> {
        if self.chunk_ends.len() < 2 {
            return Ok(());
        }
        let trie = self.dict.view().trie;
        let mut from = 0;
        for line in self
            .chunk_ends
            .split_inclusive_mut(|&end| !input[..end].ends_with(is_sentence_ender))
        {
            let Some((&mut limit, candidates)) = line.split_last_mut() else {
                continue;
            };
            let mut protected_until = 0;
            for end in candidates {
                // 同じ語が複数の文末をまたいでも、各開始位置から引くのは一度だけ。
                // 辞書にない字より前からは文末に届かないので、後ろから調べる。
                for (i, c) in input[from..*end].char_indices().rev() {
                    if trie.char_code(c) == 0 {
                        break;
                    }
                    trie.common_prefix_search(&input[..limit], from + i, |pos, _| {
                        protected_until = protected_until.max(pos);
                    })?;
                }
                from = *end;
                if *end < protected_until {
                    *end = 0;
                }
            }
            from = limit;
        }
        self.chunk_ends.retain(|&end| end != 0);
        Ok(())
    }

    /// 文ごとの解析では文分割と同じ例外表を使い、通常の解析では既定の例外表を使う。
    /// トークンの位置は `offset` を足した入力全体のバイト位置にする。
    fn tokenize_chunks(
        &mut self,
        input: &str,
        offset: usize,
        out: &mut Vec<Token>,
        (plan, cursor): (&crate::numeric::AsciiPlan, &mut usize),
        contextual_readings: &mut ContextualReadingContext<'_>,
        splitter: Option<&Splitter>,
    ) -> Result<(), DictError> {
        splitter
            .unwrap_or(&self.splitter)
            .chunk_ends_into(input, &mut self.chunk_ends);
        self.protect_dictionary_words(input)?;
        let mut start = 0;
        for &end in &self.chunk_ends {
            self.workspace.tokenize_into_prepared_collecting(
                &input[start..end],
                &self.dict,
                offset + start,
                out,
                (plan, cursor),
                contextual_readings,
            )?;
            start = end;
        }
        Ok(())
    }

    /// テキストを文に分け（[`crate::sentence`] の規則）、文ごとの範囲とトークン列を返す
    ///
    /// トークンの `start` / `end` は入力全体のバイト位置。文の前後の空白は解析しない。
    ///
    /// # Panics
    /// [`Analyzer::tokenize`] と同じ
    pub fn tokenize_sentences(
        &mut self,
        text: &str,
        options: &SplitOptions<'_>,
    ) -> Vec<(Sentence, Vec<Token>)> {
        self.try_tokenize_sentences(text, options)
            .unwrap_or_else(|e| panic!("hasami: {e}"))
    }

    /// テキストを文に分けて文ごとに解析する。辞書に不正な参照を見つけたらエラーを返す
    pub fn try_tokenize_sentences(
        &mut self,
        text: &str,
        options: &SplitOptions<'_>,
    ) -> Result<Vec<(Sentence, Vec<Token>)>, DictError> {
        let splitter = Splitter::new(options);
        let plan = crate::numeric::AsciiPlan::with_dictionary(text, 0, &self.dict)?;
        let mut cursor = 0;
        let mut out = Vec::new();
        let mut context = ContextualReadingContext::new(text, 0, None);
        for sentence in splitter.split(text) {
            let mut tokens = Vec::new();
            let range = sentence.range.clone();
            self.tokenize_chunks(
                &text[range.clone()],
                range.start,
                &mut tokens,
                (&plan, &mut cursor),
                &mut context,
                Some(&splitter),
            )?;
            out.push((sentence, tokens));
        }
        Ok(out)
    }

    /// 複数テキストをバッチ処理
    ///
    /// # Panics
    /// [`Analyzer::tokenize`] と同じ
    pub fn tokenize_batch(&mut self, inputs: &[&str]) -> Vec<Vec<Token>> {
        inputs.iter().map(|input| self.tokenize(input)).collect()
    }

    /// 複数テキストをバッチ処理する。辞書に不正な参照を見つけたらエラーを返す
    pub fn try_tokenize_batch(&mut self, inputs: &[&str]) -> Result<Vec<Vec<Token>>, DictError> {
        inputs
            .iter()
            .map(|input| self.try_tokenize(input))
            .collect()
    }
}

/// 辞書の置き場所（[`default_dict_path`] が探し、`hasami dict download` が辞書を置くディレクトリ）
///
/// 1. 環境変数 `HASAMI_DATA_DIR`
/// 2. `$XDG_DATA_HOME/hasami`
/// 3. Windows では `%LOCALAPPDATA%\hasami`（`HOME` を設定するシェルから起動しても同じ場所になるよう、
///    `HOME` より先に見る）
/// 4. `$HOME/.local/share/hasami`
///
/// 空の値は設定されていないものとみなす。どれも無ければ `None`。
pub fn data_dir() -> Option<PathBuf> {
    data_dir_from(|key| std::env::var_os(key), cfg!(windows))
}

/// [`data_dir`] の本体（環境変数の読み方を受け取る。テストで環境を書き換えずに済むように分ける）
fn data_dir_from(var: impl Fn(&str) -> Option<OsString>, windows: bool) -> Option<PathBuf> {
    let var = |key: &str| var(key).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(dir) = var(DATA_DIR_ENV) {
        return Some(dir);
    }
    if let Some(data) = var("XDG_DATA_HOME") {
        return Some(data.join("hasami"));
    }
    if windows && let Some(local) = var("LOCALAPPDATA") {
        return Some(local.join("hasami"));
    }
    var("HOME").map(|home| home.join(".local").join("share").join("hasami"))
}

/// 既定の辞書の場所を探す
///
/// 1. 環境変数 `HASAMI_DICT`（辞書ファイルのパス）。設定されていて辞書が無ければ、ほかを探さずにエラー
/// 2. 置き場所（[`data_dir`]。既定は `~/.local/share/hasami/`）の `*.hsd` から [`preferred_dict_in`] で選ぶ。
///    複数あれば推奨順（ipadic-neologd-sudachi → ipadic-neologd → ipadic → そのほかの名前順）
///
/// 見つからなければ、探した場所を並べた [`DictError::NotFound`] を返す。
pub fn default_dict_path() -> Result<PathBuf, DictError> {
    find_dict(std::env::var_os(DICT_ENV), data_dir())
}

/// [`default_dict_path`] の本体（環境変数の値と置き場所を受け取る。テストで環境を書き換えずに済むように分ける）
fn find_dict(env_dict: Option<OsString>, dir: Option<PathBuf>) -> Result<PathBuf, DictError> {
    if let Some(path) = env_dict.filter(|v| !v.is_empty()) {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Ok(path);
        }
        return Err(DictError::NotFound(vec![format!(
            "{DICT_ENV}={}",
            path.display()
        )]));
    }
    let mut searched = vec![format!("{DICT_ENV} (not set)")];
    let Some(dir) = dir else {
        searched.push(format!(
            "data directory ({DATA_DIR_ENV}, XDG_DATA_HOME{} and HOME are not set)",
            if cfg!(windows) { ", LOCALAPPDATA" } else { "" }
        ));
        return Err(DictError::NotFound(searched));
    };
    if let Some(path) = preferred_dict_in(&dir) {
        return Ok(path);
    }
    searched.push(format!("{}", dir.join("*.hsd").display()));
    Err(DictError::NotFound(searched))
}

/// 既定の探索と `dict list` で共有する、置き場所のファイルから辞書名を取り出す規則。
#[doc(hidden)]
pub fn local_dictionary_name(path: &Path) -> Option<&str> {
    let file = path.file_name()?.to_str()?;
    if file.starts_with('.') {
        return None;
    }
    file.strip_suffix(".hsd")
}

/// ディレクトリ `dir` の辞書のうち、既定の探索が選ぶもの（配布辞書の推奨順 → そのほかの `*.hsd` の名前順）。
/// 先頭が `.` のファイルと、ファイル名を UTF-8 で表せないものは候補に含めない。
pub fn preferred_dict_in(dir: &Path) -> Option<PathBuf> {
    if let Some(path) = DISTRIBUTED_DICTS
        .iter()
        .map(|name| dir.join(format!("{name}.hsd")))
        .find(|p| p.is_file())
    {
        return Some(path);
    }
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| local_dictionary_name(p).is_some() && p.is_file())
        .min()
}

/// MeCab の IPAdic 形式（品詞 4 項目・活用型・活用形・原形・読み・発音の 9 項目）
///
/// 空の素性は `*` として出す。未知語も同じ列位置なので、読みの有無で列がずれない。
pub fn format_mecab(tokens: &[Token]) -> String {
    let mut output = String::with_capacity(tokens.len() * 48 + 4);
    push_mecab(&mut output, tokens);
    output
}

/// [`format_mecab`] の出力を `output` の末尾に足す（出力用の文字列を行ごとに使い回すとき）
pub fn push_mecab(output: &mut String, tokens: &[Token]) {
    for token in tokens {
        output.push_str(&token.surface);
        // 辞書の CSV 書き出しと同じく、4 項目目に含まれるカンマは残す。
        let mut parts = token.pos.splitn(4, ',');
        let pos: [&str; 4] = std::array::from_fn(|_| parts.next().unwrap_or_default());
        let features: [&str; 5] = [
            &token.conj_type,
            &token.conj_form,
            &token.base_form,
            &token.reading,
            &token.pronunciation,
        ];
        for (i, field) in pos.into_iter().chain(features).enumerate() {
            output.push(if i == 0 { '\t' } else { ',' });
            if field.is_empty() {
                output.push('*');
            } else if field
                .bytes()
                .any(|b| matches!(b, b',' | b'"' | b'\r' | b'\n'))
            {
                output.push('"');
                for c in field.chars() {
                    if c == '"' {
                        output.push('"');
                    }
                    output.push(c);
                }
                output.push('"');
            } else {
                output.push_str(field);
            }
        }
        output.push('\n');
    }
    output.push_str("EOS\n");
}

/// Wakachi（分かち書き）出力
pub fn format_wakachi(tokens: &[Token]) -> String {
    let mut output = String::with_capacity(tokens.len() * 4);
    push_wakachi(&mut output, tokens);
    output
}

/// [`format_wakachi`] の出力を `output` の末尾に足す（末尾に改行は付けない）
pub fn push_wakachi(output: &mut String, tokens: &[Token]) {
    for (i, t) in tokens.iter().enumerate() {
        if i > 0 {
            output.push(' ');
        }
        output.push_str(&t.surface);
    }
}

#[cfg(all(test, feature = "build"))]
mod tests {
    use super::*;
    use crate::dict::{DictBuilder, DictEntry};

    fn make_analyzer() -> Analyzer {
        let mut builder = DictBuilder::new();
        let words = vec![
            ("私", 1, 1, 3000, "名詞,代名詞,一般,*", "ワタシ"),
            ("は", 2, 2, 4000, "助詞,係助詞,*,*", "ハ"),
            ("猫", 3, 3, 3500, "名詞,一般,*,*", "ネコ"),
            ("です", 4, 4, 4000, "助動詞,*,*,*", "デス"),
        ];

        for (surface, lid, rid, cost, pos, reading) in words {
            builder.add_entry(DictEntry {
                surface: surface.into(),
                left_id: lid,
                right_id: rid,
                cost,
                pos: pos.into(),
                base_form: surface.into(),
                reading: reading.into(),
                pronunciation: reading.into(),
                ..Default::default()
            });
        }

        Analyzer::from_dict(builder.build().unwrap())
    }

    #[test]
    fn test_basic_tokenize() {
        let mut analyzer = make_analyzer();
        let tokens = analyzer.tokenize("私は猫です");

        assert!(!tokens.is_empty());
        let surfaces: Vec<&str> = tokens.iter().map(|t| &*t.surface).collect();
        assert_eq!(surfaces, vec!["私", "は", "猫", "です"]);
    }

    #[test]
    fn test_wakachi() {
        let mut analyzer = make_analyzer();
        let tokens = analyzer.tokenize("私は猫です");
        let result = format_wakachi(&tokens);
        assert_eq!(result, "私 は 猫 です");
    }

    #[test]
    fn test_empty_input() {
        let mut analyzer = make_analyzer();
        let tokens = analyzer.tokenize("");
        assert!(tokens.is_empty());
    }

    #[test]
    fn test_workspace_reuse_perf() {
        let mut analyzer = make_analyzer();
        for _ in 0..100 {
            let tokens = analyzer.tokenize("私は猫です");
            assert_eq!(tokens.len(), 4);
        }
    }

    // --- 追加テスト ---

    #[test]
    fn test_chunking_does_not_split_exception_words() {
        // 文末記号を含む語（例外表の語）は、前分割で割れずに 1 語として引ける
        let mut builder = DictBuilder::new();
        for (surface, pos) in [
            ("Hey!Say!JUMP", "名詞,固有名詞,組織,*"),
            ("の", "助詞,連体化,*,*"),
            ("ライブ", "名詞,一般,*,*"),
        ] {
            builder.add_entry(DictEntry {
                surface: surface.into(),
                cost: 100,
                pos: pos.into(),
                base_form: surface.into(),
                ..Default::default()
            });
        }
        let mut analyzer = Analyzer::from_dict(builder.build().unwrap());
        let tokens = analyzer.tokenize("Hey!Say!JUMPのライブ。");
        let surfaces: Vec<&str> = tokens.iter().map(|t| &*t.surface).collect();
        assert_eq!(surfaces[..3], ["Hey!Say!JUMP", "の", "ライブ"]);
    }

    #[test]
    fn test_chunking_keeps_dictionary_words_across_enders() {
        let mut builder = DictBuilder::new();
        for surface in ["甲!乙", "甲乙", "甲!乙？丙", "丁。戊\n己", "丁。"] {
            builder.add_entry(DictEntry {
                surface: surface.into(),
                pos: "名詞,一般,*,*".into(),
                base_form: surface.into(),
                reading: "コウオツ".into(),
                ..Default::default()
            });
        }
        let mut analyzer = Analyzer::from_dict(builder.build().unwrap());
        for word in ["甲!乙", "甲乙", "甲!乙？丙"] {
            let tokens = analyzer.try_tokenize(word).unwrap();
            assert_eq!(tokens.len(), 1, "{word}");
            assert!(tokens[0].is_known);
            assert_eq!(&*tokens[0].surface, word);
            assert_eq!(&*tokens[0].reading, "コウオツ");
        }

        // 辞書語の外の文末、改行、改行をまたぐ語の中の文末は区切ったまま。
        let text = "甲乙甲!乙。丁。戊\n己";
        let tokens = analyzer.try_tokenize(text).unwrap();
        assert_eq!(
            analyzer.chunk_ends,
            [
                "甲乙甲!乙。".len(),
                "甲乙甲!乙。丁。".len(),
                "甲乙甲!乙。丁。戊\n".len(),
                text.len()
            ]
        );
        assert_eq!(&*tokens[0].surface, "甲乙");
        assert_eq!(&*tokens[1].surface, "甲!乙");
        for token in tokens {
            assert_eq!(&*token.surface, &text[token.start..token.end]);
        }

        let options = SplitOptions {
            extra_exceptions: &["甲!乙"],
            ..Default::default()
        };
        let sentences = analyzer
            .try_tokenize_sentences("甲乙。甲!乙", &options)
            .unwrap();
        assert_eq!(sentences.len(), 2);
        let tokens = &sentences[1].1;
        assert_eq!(tokens.len(), 1);
        assert!(tokens[0].is_known);
        assert_eq!(
            tokens[0].start..tokens[0].end,
            "甲乙。".len().."甲乙。甲!乙".len()
        );
    }

    #[test]
    fn test_chunking_uses_extra_exceptions_only_for_this_call() {
        // 辞書にない語でも、文分割に渡した例外が文内の前分割まで届く。
        let mut analyzer = make_analyzer();
        let text = "甲!乙";
        let options = SplitOptions {
            extra_exceptions: &[text],
            use_builtin_exceptions: false,
            ..Default::default()
        };
        let sentences = analyzer.try_tokenize_sentences(text, &options).unwrap();
        assert_eq!(sentences.len(), 1);
        assert_eq!(analyzer.chunk_ends, [text.len()]);
        analyzer.try_tokenize(text).unwrap();
        assert_eq!(analyzer.chunk_ends, ["甲!".len(), text.len()]);
    }

    #[test]
    fn test_tokenize_sentences_returns_ranges_and_absolute_positions() {
        let mut analyzer = make_analyzer();
        let text = "私は猫です。  「私は猫です？」と私は猫です。";
        let sentences = analyzer.tokenize_sentences(text, &SplitOptions::default());
        let ranges: Vec<&str> = sentences
            .iter()
            .map(|(s, _)| &text[s.range.clone()])
            .collect();
        assert_eq!(ranges, ["私は猫です。", "「私は猫です？」と私は猫です。"]);
        for (sentence, tokens) in &sentences {
            assert_eq!(tokens.first().unwrap().start, sentence.range.start);
            assert_eq!(tokens.last().unwrap().end, sentence.range.end);
            for t in tokens {
                assert_eq!(&*t.surface, &text[t.start..t.end]);
            }
        }
    }

    #[test]
    fn test_find_dict_skips_hidden_files_unless_explicit() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let hidden = dir.join(".backup.hsd");
        std::fs::write(&hidden, b"").unwrap();
        assert!(matches!(
            find_dict(None, Some(dir.to_path_buf())),
            Err(DictError::NotFound(_))
        ));
        std::fs::write(dir.join("z.hsd"), b"").unwrap();
        assert_eq!(preferred_dict_in(dir), Some(dir.join("z.hsd")));
        std::fs::write(dir.join("backup.hsd"), b"").unwrap();
        assert_eq!(preferred_dict_in(dir), Some(dir.join("backup.hsd")));
        assert_eq!(
            find_dict(Some(hidden.clone().into()), Some(dir.to_path_buf())).unwrap(),
            hidden
        );
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn test_find_dict_skips_non_utf8_file_names() {
        #[cfg(unix)]
        let mut name = {
            use std::os::unix::ffi::OsStringExt;
            OsString::from_vec(vec![0xff])
        };
        #[cfg(windows)]
        let mut name = {
            use std::os::windows::ffi::OsStringExt;
            OsString::from_wide(&[0xd800])
        };
        name.push(".hsd");
        assert_eq!(local_dictionary_name(Path::new(&name)), None);
    }

    #[test]
    fn test_find_dict_order_and_errors() {
        let dir = std::env::temp_dir().join(format!("hasami-find-dict-{}", std::process::id()));
        let hasami = dir.join("hasami");
        std::fs::create_dir_all(&hasami).unwrap();

        // 何も無ければ、探した場所を並べて NotFound
        match find_dict(None, Some(hasami.clone())) {
            Err(DictError::NotFound(searched)) => {
                assert!(
                    searched.iter().any(|s| s.contains("hasami")),
                    "{searched:?}"
                )
            }
            other => panic!("{other:?}"),
        }
        // 置き場所が決まらなければ、決める環境変数を挙げて NotFound
        match find_dict(None, None) {
            Err(DictError::NotFound(searched)) => {
                assert!(
                    searched.iter().any(|s| s.contains(DATA_DIR_ENV)),
                    "{searched:?}"
                )
            }
            other => panic!("{other:?}"),
        }
        // 推奨順の辞書が無ければ、ほかの .hsd を名前順で
        std::fs::write(hasami.join("zzz.hsd"), b"").unwrap();
        std::fs::write(hasami.join("custom.hsd"), b"").unwrap();
        assert_eq!(
            find_dict(None, Some(hasami.clone())).unwrap(),
            hasami.join("custom.hsd")
        );
        // 推奨順の辞書が優先
        std::fs::write(hasami.join("ipadic.hsd"), b"").unwrap();
        std::fs::write(hasami.join("ipadic-neologd-sudachi.hsd"), b"").unwrap();
        assert_eq!(
            find_dict(None, Some(hasami.clone())).unwrap(),
            hasami.join("ipadic-neologd-sudachi.hsd")
        );
        assert_eq!(
            preferred_dict_in(&hasami),
            Some(hasami.join("ipadic-neologd-sudachi.hsd"))
        );
        // 環境変数が最優先。指した先が無ければ、ほかを探さずにエラー
        let explicit = hasami.join("custom.hsd");
        assert_eq!(
            find_dict(Some(explicit.clone().into()), Some(hasami.clone())).unwrap(),
            explicit
        );
        let missing = hasami.join("missing.hsd");
        assert!(matches!(
            find_dict(Some(missing.into()), Some(hasami.clone())),
            Err(DictError::NotFound(_))
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_data_dir_order() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |key: &str| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| OsString::from(v))
            }
        };
        let all: &[(&str, &str)] = &[
            (DATA_DIR_ENV, "own"),
            ("XDG_DATA_HOME", "xdg"),
            ("LOCALAPPDATA", "local"),
            ("HOME", "home"),
        ];
        let under_home = Path::new("home")
            .join(".local")
            .join("share")
            .join("hasami");
        // HASAMI_DATA_DIR はそのまま（hasami を足さない）
        assert_eq!(data_dir_from(env(all), false), Some(PathBuf::from("own")));
        assert_eq!(
            data_dir_from(env(&all[1..]), false),
            Some(Path::new("xdg").join("hasami"))
        );
        // Windows では HOME より %LOCALAPPDATA% を先に見る
        assert_eq!(
            data_dir_from(env(&all[2..]), true),
            Some(Path::new("local").join("hasami"))
        );
        assert_eq!(
            data_dir_from(env(&all[2..]), false),
            Some(under_home.clone())
        );
        assert_eq!(data_dir_from(env(&all[3..]), true), Some(under_home));
        // 空の値は設定されていないものとみなす
        let empty: &[(&str, &str)] = &[(DATA_DIR_ENV, ""), ("XDG_DATA_HOME", ""), ("HOME", "")];
        assert_eq!(data_dir_from(env(empty), true), None);
        assert_eq!(data_dir_from(env(&[]), false), None);
    }

    #[test]
    fn test_tokenize_with_sentence_boundary() {
        let mut analyzer = make_analyzer();
        // "。" is a sentence boundary, each segment should be analyzed independently
        let tokens = analyzer.tokenize("私は猫です。私は猫です。");
        // Tokens should include the boundary character as unknown
        let surfaces: Vec<&str> = tokens.iter().map(|t| &*t.surface).collect();
        // Both sentences should be tokenized
        assert!(surfaces.contains(&"私"));
        assert!(surfaces.contains(&"猫"));
    }

    #[test]
    fn test_tokenize_only_boundary_chars() {
        let mut analyzer = make_analyzer();
        let tokens = analyzer.tokenize("。！？");
        // Boundary chars should still produce tokens (as unknown words)
        assert!(!tokens.is_empty());
    }

    #[test]
    fn test_format_mecab_basic() {
        let mut analyzer = make_analyzer();
        let tokens = analyzer.tokenize("私は猫です");
        let output = format_mecab(&tokens);
        assert!(output.contains("私\t"));
        assert!(output.ends_with("EOS\n"));
    }

    #[test]
    fn test_format_mecab_empty() {
        let output = format_mecab(&[]);
        assert_eq!(output, "EOS\n");
    }

    #[test]
    fn test_format_mecab_keeps_conjugation_and_empty_field_positions() {
        let mut token = make_analyzer().tokenize("猫").remove(0);
        token.surface = "食べ".into();
        token.pos = "動詞,自立,*,*".into();
        token.conj_type = "一段".into();
        token.conj_form = "連用形".into();
        token.base_form = "食べる".into();
        token.reading = "タベ".into();
        token.pronunciation = "".into();
        assert_eq!(
            format_mecab(&[token.clone()]),
            "食べ\t動詞,自立,*,*,一段,連用形,食べる,タベ,*\nEOS\n"
        );
        token.conj_type = "".into();
        token.conj_form = "".into();
        token.base_form = "".into();
        token.reading = "".into();
        assert_eq!(
            format_mecab(&[token]),
            "食べ\t動詞,自立,*,*,*,*,*,*,*\nEOS\n"
        );
    }

    #[test]
    fn test_format_mecab_quotes_features_containing_commas_and_quotes() {
        let mut token = make_analyzer().tokenize("猫").remove(0);
        token.base_form = "a,\"b\"".into();
        token.reading = "".into();
        token.pronunciation = "".into();
        let output = format_mecab(&[token]);
        let features = output.lines().next().unwrap().split_once('\t').unwrap().1;
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(features.as_bytes());
        let fields = reader.records().next().unwrap().unwrap();
        assert_eq!(fields.len(), 9);
        assert_eq!(&fields[6], "a,\"b\"");
        assert_eq!(&fields[7], "*");
        assert_eq!(&fields[8], "*");
    }

    #[test]
    fn test_format_mecab_pads_and_quotes_pos_columns() {
        let mut token = make_analyzer().tokenize("猫").remove(0);
        token.base_form = "ねこ".into();
        token.pronunciation = "ネコー".into();
        for (pos, expected) in [
            ("名詞", ["名詞", "*", "*", "*"]),
            ("", ["*", "*", "*", "*"]),
            ("名詞,,動物,", ["名詞", "*", "動物", "*"]),
            (
                "\"名詞\",一\r\n般,*,a,\"b\"",
                ["\"名詞\"", "一\r\n般", "*", "a,\"b\""],
            ),
        ] {
            token.pos = pos.into();
            let output = format_mecab(std::slice::from_ref(&token));
            let features = output
                .strip_prefix("猫\t")
                .unwrap()
                .strip_suffix("\nEOS\n")
                .unwrap();
            let mut reader = csv::ReaderBuilder::new()
                .has_headers(false)
                .from_reader(features.as_bytes());
            let mut records = reader.records();
            let fields = records.next().unwrap().unwrap();
            assert_eq!(fields.len(), 9, "{pos:?}");
            assert_eq!(fields.iter().take(4).collect::<Vec<_>>(), expected);
            assert_eq!(&fields[6], "ねこ");
            assert_eq!(&fields[7], "ネコ");
            assert_eq!(&fields[8], "ネコー");
            assert!(records.next().is_none());
        }
    }

    #[test]
    fn test_format_wakachi_empty() {
        let output = format_wakachi(&[]);
        assert_eq!(output, "");
    }

    #[test]
    fn test_tokenize_batch() {
        let mut analyzer = make_analyzer();
        let inputs = vec!["私は猫です", "私は猫です"];
        let results = analyzer.tokenize_batch(&inputs);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].len(), results[1].len());
        // Same input should produce same output
        let s0: Vec<&str> = results[0].iter().map(|t| &*t.surface).collect();
        let s1: Vec<&str> = results[1].iter().map(|t| &*t.surface).collect();
        assert_eq!(s0, s1);
    }

    #[test]
    fn test_tokenize_batch_empty() {
        let mut analyzer = make_analyzer();
        let inputs: Vec<&str> = vec![];
        let results = analyzer.tokenize_batch(&inputs);
        assert!(results.is_empty());
    }

    #[test]
    fn test_token_positions() {
        let mut analyzer = make_analyzer();
        let input = "私は猫です";
        let tokens = analyzer.tokenize(input);
        // Verify token positions cover the entire input without gaps
        let mut pos = 0;
        for t in &tokens {
            assert_eq!(t.start, pos, "Gap in token positions at byte {}", pos);
            assert!(t.end > t.start);
            // Verify surface matches the input slice
            assert_eq!(&*t.surface, &input[t.start..t.end]);
            pos = t.end;
        }
        assert_eq!(pos, input.len());
    }

    #[test]
    fn test_token_fields() {
        let mut analyzer = make_analyzer();
        let tokens = analyzer.tokenize("私は猫です");
        let watashi = &tokens[0];
        assert_eq!(&*watashi.surface, "私");
        assert_eq!(&*watashi.pos, "名詞,代名詞,一般,*");
        assert_eq!(&*watashi.base_form, "私");
        assert_eq!(&*watashi.reading, "ワタシ");
        assert!(watashi.is_known);
    }

    #[test]
    fn test_unknown_word_handling() {
        let mut analyzer = make_analyzer();
        // "犬" is not in our test dictionary, should be handled as unknown
        let tokens = analyzer.tokenize("犬");
        assert!(!tokens.is_empty());
        let dog = &tokens[0];
        assert_eq!(&*dog.surface, "犬");
        assert!(!dog.is_known);
    }

    #[test]
    fn test_whitespace_only() {
        let mut analyzer = make_analyzer();
        // 半角空白・タブ・改行はトークンにしない（MeCab と同じ）
        for input in ["   ", "\t", " \n ", "\r\n"] {
            assert!(analyzer.tokenize(input).is_empty(), "{input:?}");
        }
    }

    #[test]
    fn test_mixed_known_unknown() {
        let mut analyzer = make_analyzer();
        let tokens = analyzer.tokenize("私はDOGです");
        assert!(tokens.len() >= 3);
        // "私" should be known, "DOG" unknown, "です" known
        let known: Vec<bool> = tokens.iter().map(|t| t.is_known).collect();
        assert!(known[0]); // 私
    }

    #[test]
    fn test_format_mecab_with_reading() {
        let mut analyzer = make_analyzer();
        let tokens = analyzer.tokenize("私は猫です");
        let output = format_mecab(&tokens);
        // Should include reading
        assert!(output.contains("ワタシ"));
    }

    #[test]
    fn test_tokenize_consistency() {
        let mut analyzer = make_analyzer();
        // Same input should always produce same output
        let t1 = analyzer.tokenize("私は猫です");
        let t2 = analyzer.tokenize("私は猫です");
        assert_eq!(t1.len(), t2.len());
        for (a, b) in t1.iter().zip(t2.iter()) {
            assert_eq!(&*a.surface, &*b.surface);
        }
    }
}

#[cfg(all(test, feature = "build"))]
mod known_word_spans_tests {
    use super::*;
    use crate::dict::{DictBuilder, DictEntry};

    #[test]
    fn selected_known_utf8_ranges_keep_default_fields_and_larger_words() {
        let mut builder = DictBuilder::new();
        for (surface, reading) in [
            ("ZX10仕様書", "ゼットエックスジューシヨーショ"),
            ("1B", "ファーストベースマン"),
            ("M4", "エヌジーシー"),
        ] {
            builder.add_entry(DictEntry {
                surface: surface.into(),
                base_form: surface.into(),
                pos: "名詞,固有名詞,一般,*".into(),
                reading: reading.into(),
                pronunciation: reading.into(),
                cost: -20000,
                ..Default::default()
            });
        }
        let mut analyzer = Analyzer::from_dict(builder.build().unwrap());
        let input = "前:ZX10仕様書。ZX1B-90Q";
        let before = analyzer.try_tokenize(input).unwrap();
        let expected: Vec<_> = before
            .iter()
            .filter(|token| token.is_known)
            .map(|token| token.start..token.end)
            .collect();
        let spans = analyzer.known_word_spans(input).unwrap();
        assert_eq!(spans, expected);
        let start = input.find("ZX10仕様書").unwrap();
        assert!(spans.contains(&(start..start + "ZX10仕様書".len())));
        assert!(spans.iter().all(|span| {
            input.is_char_boundary(span.start)
                && input.is_char_boundary(span.end)
                && input.get(span.clone()).is_some()
        }));
        assert_eq!(
            format!("{before:?}"),
            format!("{:?}", analyzer.try_tokenize(input).unwrap())
        );
        assert!(analyzer.known_word_spans("").unwrap().is_empty());
    }
}
