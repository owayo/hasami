//! 伏せ字の「〇〇」を 1 語にまとめ、マルと読む。
//!
//! 漢数字の零「〇」は、数詞の桁（二〇〇〇年・一〇人）にも、名前や語を伏せる記号（〇〇さん・〇〇部）にも
//! 使われる。2 字以上の「〇」だけの並びで、前後に数字・位・小数点・識別子の字が無いものを伏せ字と
//! みなし、字数ぶんのマルを読みにする（〇〇さん、〇〇部、〇〇円）。年月・時刻の単位が続く並び
//! （〇〇年代、一二時〇〇分）は 2 桁の数字なので変えない。1 字だけの「〇」は零（〇・五）や選択肢の
//! 記号と区別できないので変えない。

use super::{Token, combined_word_cost};
use crate::anchors::Anchors;
use std::ops::Range;
use std::sync::Arc;

/// 「〇」が無ければ何もしない
pub(super) fn may_apply(anchors: Anchors) -> bool {
    anchors.intersects(Anchors::KANJI_ZERO)
}

/// 辞書の数詞として選ばれた 1 字の「〇」
fn zero(token: &Token) -> bool {
    token.surface.as_ref() == "〇"
        && token.is_known_base_form()
        && token.pos.as_ref() == "名詞,数,*,*"
        && matches!(token.reading.as_ref(), "レイ" | "ゼロ")
}

/// 伏せ字の前後に来ると、桁・番号・型番の一部になる字
fn numeric_neighbor(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(
            c,
            '０'..='９'
                | 'Ａ'..='Ｚ'
                | 'ａ'..='ｚ'
                | '〇'
                | '零'
                | '一'
                | '二'
                | '三'
                | '四'
                | '五'
                | '六'
                | '七'
                | '八'
                | '九'
                | '十'
                | '百'
                | '千'
                | '万'
                | '億'
                | '兆'
                | '第'
                | '点'
                | '.'
                | '．'
                | '・'
                | ','
                | '，'
                | ':'
                | '：'
                | '/'
                | '／'
                | '-'
                | '－'
                | '−'
                | '‐'
                | '–'
                | '—'
                | '―'
                | '_'
                | '%'
                | '％'
        )
}

/// 今回のチャンクで追加されたトークン（`first` 以降）のうち、伏せ字の並びを 1 語にまとめる
pub(super) fn apply(
    input: &str,
    offset: usize,
    out: &mut Vec<Token>,
    first: usize,
    protected: &[Range<usize>],
) {
    let (mut read, mut write) = (first, first);
    while read < out.len() {
        let start = read;
        read += 1;
        if zero(&out[start]) {
            while read < out.len() && out[read - 1].end == out[read].start && zero(&out[read]) {
                read += 1;
            }
            if read - start >= 2 && placeholder(input, offset, out, start..read, protected) {
                let count = read - start;
                let (begin, end) = (out[start].start, out[read - 1].end);
                let surface: Arc<str> = Arc::from("〇".repeat(count));
                let reading: Arc<str> = Arc::from("マル".repeat(count));
                out[write] = Token {
                    surface: Arc::clone(&surface),
                    base_form: surface,
                    start: begin,
                    end,
                    pos: Arc::from("名詞,一般,*,*"),
                    conj_type: Arc::from(""),
                    conj_form: Arc::from(""),
                    reading: Arc::clone(&reading),
                    pronunciation: reading,
                    word_cost: combined_word_cost(&out[start..read]),
                    is_known: false,
                };
                write += 1;
                continue;
            }
        }
        for i in start..read {
            out.swap(write, i);
            write += 1;
        }
    }
    out.truncate(write);
}

/// 「〇」の並び `run` が伏せ字か（桁・番号・数量の一部でないか）
fn placeholder(
    input: &str,
    offset: usize,
    out: &[Token],
    run: Range<usize>,
    protected: &[Range<usize>],
) -> bool {
    let (begin, end) = (out[run.start].start, out[run.end - 1].end);
    if crate::numeric::overlaps_protected(protected, begin, end) {
        return false;
    }
    let (Some(local_begin), Some(local_end)) = (begin.checked_sub(offset), end.checked_sub(offset))
    else {
        return false;
    };
    let (Some(before), Some(after)) = (input.get(..local_begin), input.get(local_end..)) else {
        return false;
    };
    if before.chars().next_back().is_some_and(numeric_neighbor)
        || after.chars().next().is_some_and(numeric_neighbor)
    {
        return false;
    }
    // 「〇〇年代」「〇〇年」「一二時〇〇分」は 2 桁の数字（ゼロゼロ）。年月・時刻の単位と数詞が続けば変えない
    !out.get(run.end).is_some_and(|next| {
        next.start == end
            && (next.pos.as_ref() == "名詞,数,*,*"
                || matches!(
                    next.surface.as_ref(),
                    "年" | "年代" | "年度" | "年間" | "月" | "日" | "時" | "分" | "秒"
                ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 入力を 1 字ずつのトークンにする（「〇」は数詞のレイ、ほかは読みが表層形と同じ名詞）
    fn tokens(input: &str, offset: usize) -> Vec<Token> {
        input
            .char_indices()
            .map(|(i, c)| {
                let surface: Arc<str> = Arc::from(c.to_string());
                let (pos, reading) = match c {
                    '〇' => ("名詞,数,*,*", "レイ".to_string()),
                    '年' | '分' | '円' | '人' => ("名詞,接尾,助数詞,*", c.to_string()),
                    _ => ("名詞,一般,*,*", c.to_string()),
                };
                Token {
                    surface: Arc::clone(&surface),
                    base_form: surface,
                    start: offset + i,
                    end: offset + i + c.len_utf8(),
                    pos: Arc::from(pos),
                    conj_type: Arc::from(""),
                    conj_form: Arc::from(""),
                    reading: Arc::from(reading.as_str()),
                    pronunciation: Arc::from(reading.as_str()),
                    word_cost: 10,
                    is_known: true,
                }
            })
            .collect()
    }

    fn surfaces(input: &str, protected: &[Range<usize>]) -> Vec<(String, String)> {
        let offset = 11;
        let mut out = tokens("前", 0);
        let prior = format!("{:?}", out[0]);
        out.extend(tokens(input, offset));
        apply(input, offset, &mut out, 1, protected);
        // 今回の区間より前のトークンは変えない
        assert_eq!(format!("{:?}", out[0]), prior);
        out[1..]
            .iter()
            .map(|t| (t.surface.to_string(), t.reading.to_string()))
            .collect()
    }

    fn pair(surface: &str, reading: &str) -> (String, String) {
        (surface.to_string(), reading.to_string())
    }

    #[test]
    fn runs_of_circles_become_one_placeholder_word() {
        assert_eq!(
            surfaces("〇〇様", &[]),
            [pair("〇〇", "マルマル"), pair("様", "様")]
        );
        assert_eq!(surfaces("〇〇〇", &[]), [pair("〇〇〇", "マルマルマル")]);
        // 助数詞でも、年月・時刻の単位でなければ伏せ字
        assert_eq!(
            surfaces("〇〇円", &[]),
            [pair("〇〇", "マルマル"), pair("円", "円")]
        );
        assert_eq!(
            surfaces("〇〇人", &[]),
            [pair("〇〇", "マルマル"), pair("人", "人")]
        );
        let merged = {
            let offset = 5;
            let mut out = tokens("株〇〇", offset);
            apply("株〇〇", offset, &mut out, 0, &[]);
            out.pop().unwrap()
        };
        assert_eq!((merged.start, merged.end), (8, 14));
        assert_eq!(merged.pos.as_ref(), "名詞,一般,*,*");
        assert_eq!(merged.base_form, merged.surface);
        assert_eq!(merged.word_cost, 20);
        assert!(!merged.is_known);
    }

    #[test]
    fn digits_single_circles_time_units_and_protected_ranges_are_kept() {
        // 1 字ずつのまま（「〇」はレイ）
        let split = |input: &str| -> Vec<(String, String)> {
            input
                .chars()
                .map(|c| {
                    let s = c.to_string();
                    pair(&s, if c == '〇' { "レイ" } else { &s })
                })
                .collect()
        };
        for input in [
            "〇",
            "〇様",
            // 2 桁の数字
            "〇〇年",
            "〇〇分",
            // 桁・番号・小数の一部
            "二〇〇",
            "〇〇七",
            "第〇〇",
            "〇〇・五",
            "A〇〇",
            "〇〇1",
            "〇〇万",
        ] {
            assert_eq!(surfaces(input, &[]), split(input), "{input}");
        }
        // 保護された範囲に掛かる並び
        let covered = 11..14;
        assert_eq!(
            surfaces("〇〇様", std::slice::from_ref(&covered)),
            split("〇〇様")
        );
        // 空白を挟む「〇 〇」は続かない
        let offset = 0;
        let mut out = tokens("〇 〇", offset);
        out.remove(1);
        apply("〇 〇", offset, &mut out, 0, &[]);
        assert_eq!(out.len(), 2);
    }
}
