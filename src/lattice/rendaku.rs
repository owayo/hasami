//! 複合語の後ろの要素の連濁のうち、読みだけを補う語（会社=ガイシャ、不足=ブソク）。
//!
//! 「広告会社」「勉強不足」は辞書では 2 語に分かれ、後ろの語が単独の読み（カイシャ・フソク）になる。
//! 前の語が隙間なく続く名詞で、後ろの語がその複合語の主要部になる並びだけ、読みと発音を連濁形にする。
//! 語の境界・品詞・単語コストは変えない。時を表す名詞や代名詞の後（今日会社に行く、彼会社を辞めた）と、
//! 数量の後（一セット不足する）は別の文節なので変えない。

use super::Token;
use std::ops::Range;
use std::sync::Arc;

/// (表層形, 品詞, 単独の読み, 連濁した読み)
const WORDS: [(&str, &str, &str, &str); 2] = [
    ("会社", "名詞,一般,*,*", "カイシャ", "ガイシャ"),
    ("不足", "名詞,サ変接続,*,*", "フソク", "ブソク"),
];

/// 対象の語か。全トークンに掛かるので、表層形の比較だけで返す
#[inline]
pub(super) fn target(surface: &str) -> bool {
    matches!(surface, "会社" | "不足")
}

/// 名詞として解析されても、後ろの語と複合語を作らず文節を分ける語（時・程度・数量を表す語）。
/// 「毎日会社に行く」「相当不足している」「幾つ不足するか」
const ADVERBIAL: &[&str] = &[
    "毎日",
    "今日",
    "明日",
    "昨日",
    "本日",
    "当日",
    "翌日",
    "先日",
    "今",
    "最近",
    "現在",
    "当時",
    "以前",
    "今後",
    "普段",
    "結局",
    "朝",
    "昼",
    "夜",
    "幾つ",
    "いくつ",
    "相当",
    "若干",
    "多少",
    "大変",
    "一部",
    "全部",
    "結構",
    "絶対",
    "当然",
    "随分",
    "大分",
    "少々",
    "実際",
];

/// 複合語の前の要素になる名詞か（時・数量・指示の語と、別の読みを持つ形式的な語を除く）
fn modifier(previous: &Token, word: &str) -> bool {
    if !previous.is_known
        || previous.reading.is_empty()
        || ADVERBIAL.contains(&previous.surface.as_ref())
    {
        return false;
    }
    let pos = previous.pos.as_ref();
    let compound = pos == "名詞,一般,*,*"
        || pos == "名詞,サ変接続,*,*"
        || pos == "名詞,接尾,一般,*"
        || pos == "名詞,固有名詞,一般,*"
        || pos == "名詞,固有名詞,組織,*";
    match word {
        // 「弊社会社案内」「各社会社概要」は「会社案内」「会社概要」の前に会社を指す語が付いた並び
        "会社" => {
            (compound || pos == "名詞,形容動詞語幹,*,*" || pos.starts_with("名詞,固有名詞,地域,"))
                && !previous.surface.ends_with('社')
        }
        _ => compound,
    }
}

/// 位置 `i` の語（[`target`] が真）の読みを、複合語の後ろの要素なら連濁形にする
pub(super) fn apply(tokens: &mut [Token], i: usize, protected: &[Range<usize>]) {
    let token = &tokens[i];
    let Some(&(_, pos, plain, voiced)) = WORDS.iter().find(|w| w.0 == token.surface.as_ref())
    else {
        return;
    };
    if !token.is_known_base_form()
        || token.pos.as_ref() != pos
        || token.reading.as_ref() != plain
        || token.pronunciation.as_ref() != plain
    {
        return;
    }
    let Some(previous) = i.checked_sub(1).map(|p| &tokens[p]) else {
        return;
    };
    if previous.end != token.start || !modifier(previous, &token.surface) {
        return;
    }
    // 「資材不足する」のように「する」が続く語は述語（資材が不足する）で、複合語の主要部ではない
    if tokens.get(i + 1).is_some_and(|next| {
        next.start == token.end
            && next.pos.starts_with("動詞,")
            && next.base_form.as_ref() == "する"
    }) {
        return;
    }
    // 「一セット不足」「三人分不足」のように、数量に続く語は述語。隙間なく続く名詞の列を遡って数詞を探す
    let mut start = previous.start;
    for earlier in tokens[..i - 1].iter().rev() {
        if earlier.end != start || !earlier.pos.starts_with("名詞,") {
            break;
        }
        if earlier.pos.as_ref() == "名詞,数,*,*" {
            return;
        }
        start = earlier.start;
    }
    if protected
        .iter()
        .any(|range| range.start < token.end && previous.start < range.end)
    {
        return;
    }
    let reading: Arc<str> = Arc::from(voiced);
    let token = &mut tokens[i];
    token.reading = Arc::clone(&reading);
    token.pronunciation = reading;
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOUN: &str = "名詞,一般,*,*";
    const SAHEN: &str = "名詞,サ変接続,*,*";

    fn tokens(specs: &[(&str, &str, &str)]) -> Vec<Token> {
        let mut start = 3;
        specs
            .iter()
            .map(|&(surface, pos, reading)| {
                let token = Token {
                    surface: Arc::from(surface),
                    start,
                    end: start + surface.len(),
                    pos: Arc::from(pos),
                    conj_type: Arc::from(""),
                    conj_form: Arc::from(""),
                    base_form: Arc::from(surface),
                    reading: Arc::from(reading),
                    pronunciation: Arc::from(reading),
                    word_cost: 7,
                    is_known: true,
                };
                start = token.end;
                token
            })
            .collect()
    }

    fn reading_after(mut tokens: Vec<Token>, protected: &[Range<usize>]) -> String {
        let before: Vec<_> = tokens
            .iter()
            .map(|t| (t.start, t.end, t.pos.clone()))
            .collect();
        for i in 0..tokens.len() {
            if target(&tokens[i].surface) {
                apply(&mut tokens, i, protected);
            }
        }
        // 語の境界と品詞は変えず、読みと発音をそろえて変える
        let after: Vec<_> = tokens
            .iter()
            .map(|t| (t.start, t.end, t.pos.clone()))
            .collect();
        assert_eq!(before, after);
        assert!(tokens.iter().all(|t| t.reading == t.pronunciation));
        tokens.iter().map(|t| t.reading.as_ref()).collect()
    }

    #[test]
    fn compound_heads_are_voiced_after_an_adjacent_noun() {
        for (specs, expected) in [
            (
                &[("広告", NOUN, "コウコク"), ("会社", NOUN, "カイシャ")][..],
                "コウコクガイシャ",
            ),
            (
                &[("製造", SAHEN, "セイゾウ"), ("会社", NOUN, "カイシャ")][..],
                "セイゾウガイシャ",
            ),
            (
                &[
                    ("有名", "名詞,形容動詞語幹,*,*", "ユウメイ"),
                    ("会社", NOUN, "カイシャ"),
                ][..],
                "ユウメイガイシャ",
            ),
            (
                &[("勉強", SAHEN, "ベンキョウ"), ("不足", SAHEN, "フソク")][..],
                "ベンキョウブソク",
            ),
            (
                &[("資材", NOUN, "シザイ"), ("不足", SAHEN, "フソク")][..],
                "シザイブソク",
            ),
        ] {
            assert_eq!(reading_after(tokens(specs), &[]), expected, "{specs:?}");
        }
    }

    #[test]
    fn separate_phrases_quantities_and_predicates_keep_the_plain_reading() {
        let suru = ("する", "動詞,自立,*,*", "スル");
        for specs in [
            // 文節の頭
            &[("会社", NOUN, "カイシャ")][..],
            // 時・代名詞・程度の語は別の文節
            &[
                ("今日", "名詞,副詞可能,*,*", "キョウ"),
                ("会社", NOUN, "カイシャ"),
            ][..],
            &[
                ("毎日", "名詞,固有名詞,組織,*", "マイニチ"),
                ("会社", NOUN, "カイシャ"),
            ][..],
            &[
                ("彼", "名詞,代名詞,一般,*", "カレ"),
                ("会社", NOUN, "カイシャ"),
            ][..],
            &[("相当", NOUN, "ソウトウ"), ("不足", SAHEN, "フソク")][..],
            // 会社を指す語に続く「会社案内」
            &[("弊社", NOUN, "ヘイシャ"), ("会社", NOUN, "カイシャ")][..],
            // 数量に続く述語
            &[
                ("三", "名詞,数,*,*", "サン"),
                ("個", "名詞,接尾,助数詞,*", "コ"),
                ("不足", SAHEN, "フソク"),
            ][..],
            &[
                ("一", "名詞,数,*,*", "イチ"),
                ("セット", NOUN, "セット"),
                ("不足", SAHEN, "フソク"),
            ][..],
            // 「する」が続く述語
            &[("資材", NOUN, "シザイ"), ("不足", SAHEN, "フソク"), suru][..],
            // 助詞を挟む
            &[
                ("資材", NOUN, "シザイ"),
                ("が", "助詞,格助詞,一般,*", "ガ"),
                ("不足", SAHEN, "フソク"),
            ][..],
        ] {
            let expected: String = specs.iter().map(|s| s.2).collect();
            assert_eq!(reading_after(tokens(specs), &[]), expected, "{specs:?}");
        }
    }

    #[test]
    fn gaps_protection_unknown_words_and_other_readings_are_kept() {
        let pair = [("広告", NOUN, "コウコク"), ("会社", NOUN, "カイシャ")];
        // 空白を挟む
        let mut spaced = tokens(&pair);
        spaced[1].start += 1;
        spaced[1].end += 1;
        assert_eq!(reading_after(spaced, &[]), "コウコクカイシャ");
        // 保護された範囲
        let protected = tokens(&pair);
        let range = protected[0].start..protected[0].end;
        assert_eq!(reading_after(protected, &[range]), "コウコクカイシャ");
        // 未知語の前項と、対象の語自身が未知語
        let mut unknown = tokens(&pair);
        unknown[0].is_known = false;
        assert_eq!(reading_after(unknown, &[]), "コウコクカイシャ");
        let mut unknown = tokens(&pair);
        unknown[1].is_known = false;
        assert_eq!(reading_after(unknown, &[]), "コウコクカイシャ");
        // 既に別の読み・別の品詞
        assert_eq!(
            reading_after(
                tokens(&[("広告", NOUN, "コウコク"), ("会社", NOUN, "ガイシャ")]),
                &[]
            ),
            "コウコクガイシャ"
        );
        assert_eq!(
            reading_after(
                tokens(&[
                    ("広告", NOUN, "コウコク"),
                    ("会社", "名詞,固有名詞,組織,*", "カイシャ")
                ]),
                &[]
            ),
            "コウコクカイシャ"
        );
    }
}
