//! 「何」に続く数詞・助数詞の読み。
//!
//! 数量を尋ねる「何」はナンと読み、後ろの位と助数詞に「三」と同じ連濁・半濁音を起こす
//! （何百=ナンビャク、何千=ナンゼン、何本=ナンボン、何杯=ナンバイ、何分=ナンプン、何軒=ナンゲン）。
//! 種類を尋ねる「何県」「何課」「何色」「何語」はナニなので、数量を数える語に限る。
//! 和語の読み（三日=ミッカ、二人=フタリ）は起こさない（何日=ナンニチ、何人=ナンニン）。
//!
//! 位の「何百」を先に直しておくと、続く助数詞は通常の音便（[`super::apply_counter_readings`]）が
//! 位の読みから決める（何百本=ナンビャッポン、何千本=ナンゼンボン）。

use super::{Counter, Ending, Numeral, apply_counter_reading, counter, has_reading, set_readings};
use crate::anchors::Anchors;
use crate::lattice::Token;
use std::ops::Range;

/// 「何」は同形語の錨（[`Anchors::HOMOGRAPH`]）に含まれる。チャンクに無ければ何もしない
pub(crate) fn may_apply(anchors: Anchors) -> bool {
    anchors.intersects(Anchors::HOMOGRAPH)
}

/// 数量を尋ねる「何」になり得る語か（数詞のナン、または代名詞のナニ・ナン）
fn interrogative(token: &Token) -> bool {
    token.surface.as_ref() == "何"
        && token.is_known_base_form()
        && matches!(token.pos.as_ref(), "名詞,数,*,*" | "名詞,代名詞,一般,*")
        && (has_reading(token, &["ナン"]) || has_reading(token, &["ナニ"]))
}

/// 助数詞の表に無いが、数量を数える単位として「何」をナンと読ませる語
fn counted_unit(token: &Token) -> bool {
    token.is_known_base_form()
        && token.pos.starts_with("名詞,")
        && matches!(
            token.surface.as_ref(),
            "種類"
                | "世代"
                | "パターン"
                | "段階"
                | "通り"
                | "年"
                | "年間"
                | "枚"
                | "台"
                | "名"
                | "度"
                | "倍"
                | "円"
                | "秒"
                | "番"
                | "番目"
                | "位"
                | "層"
                | "文字"
                | "パーセント"
                | "ページ"
                | "メートル"
                | "ポイント"
        )
}

/// 接尾辞として選ばれた は行の助数詞（「何杯」の杯が 名詞,接尾,一般 になる）の、三と同じ連濁形
fn voiced_suffix(token: &Token) -> Option<&'static str> {
    if !token.is_known_base_form() || token.pos.as_ref() != "名詞,接尾,一般,*" {
        return None;
    }
    match (token.surface.as_ref(), token.reading.as_ref()) {
        ("杯", "ハイ") => Some("バイ"),
        ("本", "ホン") => Some("ボン"),
        ("匹", "ヒキ") => Some("ビキ"),
        _ => None,
    }
}

fn overlaps(protected: &[Range<usize>], token: &Token) -> bool {
    protected
        .iter()
        .any(|range| range.start < token.end && token.start < range.end)
}

/// 1 語の名詞になった「何分」（ナニブン）が時間の長さ・時刻を尋ねる並びか。
/// 「何分にも」「何分の（ご配慮）」と、副詞の「何分よろしく」は変えない
fn asks_minutes(tokens: &[Token], i: usize) -> bool {
    let token = &tokens[i];
    if token.surface.as_ref() != "何分"
        || !token.is_known_base_form()
        || token.pos.as_ref() != "名詞,一般,*,*"
        || !has_reading(token, &["ナニブン"])
    {
        return false;
    }
    let Some(next) = tokens.get(i + 1).filter(|next| next.start == token.end) else {
        return false;
    };
    if !next.is_known {
        return false;
    }
    let pos = next.pos.as_ref();
    (pos.starts_with("助詞,")
        && matches!(
            next.surface.as_ref(),
            "も" | "か" | "くらい" | "ぐらい" | "ほど" | "で"
        ))
        || (pos == "助動詞,*,*,*" && matches!(next.base_form.as_ref(), "だ" | "です"))
        || (pos.starts_with("動詞,")
            && matches!(
                next.base_form.as_ref(),
                "かかる" | "掛かる" | "待つ" | "経つ" | "たつ"
            ))
        || (pos.starts_with("名詞,")
            && matches!(
                next.surface.as_ref(),
                "後" | "前" | "間" | "以内" | "以上" | "おき"
            ))
}

/// 「何」とそれに続く 1 語の読みを直す。語の境界・品詞・単語コストは変えない
pub(crate) fn apply(tokens: &mut [Token], protected: &[Range<usize>]) {
    for i in 0..tokens.len() {
        // 同形語の錨のある区間では全トークンに掛かるので、「何」で始まる語だけ先へ進む
        if !tokens[i].surface.starts_with('何') {
            continue;
        }
        if asks_minutes(tokens, i) && !overlaps(protected, &tokens[i]) {
            set_readings(&mut tokens[i], "ナンプン", "ナンプン");
        }
    }
    for i in 1..tokens.len() {
        if tokens[i - 1].surface.as_ref() != "何"
            || tokens[i - 1].end != tokens[i].start
            || !interrogative(&tokens[i - 1])
            || overlaps(protected, &tokens[i - 1])
            || overlaps(protected, &tokens[i])
        {
            continue;
        }
        let (before, after) = tokens.split_at_mut(i);
        let (what, next) = (&mut before[i - 1], &mut after[0]);
        // 位の数詞（何十・何百・何千・何万・何億）と、助数詞の表にある語
        let place = next.is_known_base_form()
            && next.pos.as_ref() == "名詞,数,*,*"
            && matches!(
                next.surface.as_ref(),
                "十" | "百" | "千" | "万" | "億" | "兆"
            );
        let kind = counter(next);
        // 種類を尋ねる「何県」「何課」はナニのまま
        if kind.is_some() && matches!(next.surface.as_ref(), "県" | "都" | "府" | "課") {
            continue;
        }
        let voiced = voiced_suffix(next);
        if !place && kind.is_none() && voiced.is_none() && !counted_unit(next) {
            continue;
        }
        set_readings(what, "ナン", "ナン");
        if let Some(reading) = voiced {
            set_readings(next, reading, reading);
        } else if let Some(kind) = kind {
            // 「三」と同じ語形として音便を決める。和語の読み（日・人・つ）は使わない
            let numeral = Numeral {
                ending: Ending::Three,
                tails: &["ナン"],
                day: None,
                whole_day: false,
                person: false,
                native: None,
            };
            // 箱（三箱はサンバコ）は表が十箱しか持たないので、ここで補う
            if matches!(kind, Counter::Box) && has_reading(next, &["ハコ"]) {
                set_readings(next, "バコ", "バコ");
            } else {
                apply_counter_reading(what, next, kind, &numeral);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    const NUMBER: &str = "名詞,数,*,*";
    const PRONOUN: &str = "名詞,代名詞,一般,*";
    const COUNTER: &str = "名詞,接尾,助数詞,*";

    fn tokens(specs: &[(&str, &str, &str)]) -> Vec<Token> {
        let mut start = 0;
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
                    word_cost: 0,
                    is_known: true,
                };
                start = token.end;
                token
            })
            .collect()
    }

    fn reading(tokens: &[Token]) -> String {
        tokens.iter().map(|t| t.reading.as_ref()).collect()
    }

    #[test]
    fn interrogative_voices_places_and_counters_like_three() {
        for (specs, expected) in [
            (
                &[("何", NUMBER, "ナン"), ("百", NUMBER, "ヒャク")][..],
                "ナンビャク",
            ),
            (
                &[("何", NUMBER, "ナン"), ("千", NUMBER, "セン")][..],
                "ナンゼン",
            ),
            (
                &[("何", NUMBER, "ナン"), ("万", NUMBER, "マン")][..],
                "ナンマン",
            ),
            (
                &[("何", PRONOUN, "ナニ"), ("千", NUMBER, "セン")][..],
                "ナンゼン",
            ),
            (
                &[("何", NUMBER, "ナン"), ("本", COUNTER, "ホン")][..],
                "ナンボン",
            ),
            (
                &[("何", NUMBER, "ナン"), ("杯", COUNTER, "ハイ")][..],
                "ナンバイ",
            ),
            (
                &[("何", NUMBER, "ナン"), ("匹", COUNTER, "ヒキ")][..],
                "ナンビキ",
            ),
            (
                &[("何", NUMBER, "ナン"), ("軒", COUNTER, "ケン")][..],
                "ナンゲン",
            ),
            (
                &[("何", NUMBER, "ナン"), ("分", COUNTER, "フン")][..],
                "ナンプン",
            ),
            (
                &[("何", NUMBER, "ナン"), ("歩", COUNTER, "ホ")][..],
                "ナンポ",
            ),
            (
                &[("何", NUMBER, "ナン"), ("遍", COUNTER, "ヘン")][..],
                "ナンベン",
            ),
            (
                &[("何", NUMBER, "ナン"), ("泊", COUNTER, "ハク")][..],
                "ナンパク",
            ),
            (
                &[("何", PRONOUN, "ナニ"), ("杯", "名詞,接尾,一般,*", "ハイ")][..],
                "ナンバイ",
            ),
            (
                &[
                    ("何", PRONOUN, "ナニ"),
                    ("種類", "名詞,一般,*,*", "シュルイ"),
                ][..],
                "ナンシュルイ",
            ),
            // 和語の読みにしない
            (
                &[("何", NUMBER, "ナン"), ("日", COUNTER, "ニチ")][..],
                "ナンニチ",
            ),
            (
                &[("何", NUMBER, "ナン"), ("人", COUNTER, "ニン")][..],
                "ナンニン",
            ),
            // 促音化しない
            (
                &[("何", NUMBER, "ナン"), ("回", COUNTER, "カイ")][..],
                "ナンカイ",
            ),
            (
                &[("何", NUMBER, "ナン"), ("個", COUNTER, "コ")][..],
                "ナンコ",
            ),
            (
                &[("何", NUMBER, "ナン"), ("冊", COUNTER, "サツ")][..],
                "ナンサツ",
            ),
            (
                &[("何", NUMBER, "ナン"), ("時", COUNTER, "ジ")][..],
                "ナンジ",
            ),
        ] {
            let mut tokens = tokens(specs);
            apply(&mut tokens, &[]);
            assert_eq!(reading(&tokens), expected, "{specs:?}");
            assert!(tokens.iter().all(|t| t.reading == t.pronunciation));
        }
    }

    #[test]
    fn kind_questions_gaps_and_protected_ranges_keep_their_readings() {
        for (specs, expected) in [
            // 種類を尋ねる語はナニのまま
            (
                &[("何", PRONOUN, "ナニ"), ("県", COUNTER, "ケン")][..],
                "ナニケン",
            ),
            (
                &[("何", PRONOUN, "ナニ"), ("課", COUNTER, "カ")][..],
                "ナニカ",
            ),
            (
                &[("何", PRONOUN, "ナニ"), ("色", "名詞,一般,*,*", "イロ")][..],
                "ナニイロ",
            ),
            (
                &[("何", PRONOUN, "ナニ"), ("語", COUNTER, "ゴ")][..],
                "ナニゴ",
            ),
            // 数詞でも和語の「一つ」は数量の問いではない
            (
                &[("何", PRONOUN, "ナニ"), ("一つ", "名詞,一般,*,*", "ヒトツ")][..],
                "ナニヒトツ",
            ),
            (
                &[("何", PRONOUN, "ナニ"), ("を", "助詞,格助詞,一般,*", "ヲ")][..],
                "ナニヲ",
            ),
        ] {
            let mut tokens = tokens(specs);
            apply(&mut tokens, &[]);
            assert_eq!(reading(&tokens), expected, "{specs:?}");
        }
        // 空白を挟む
        let mut spaced = tokens(&[("何", NUMBER, "ナン"), ("百", NUMBER, "ヒャク")]);
        spaced[1].start += 1;
        spaced[1].end += 1;
        apply(&mut spaced, &[]);
        assert_eq!(reading(&spaced), "ナンヒャク");
        // 保護された範囲
        let mut protected = tokens(&[("何", NUMBER, "ナン"), ("百", NUMBER, "ヒャク")]);
        let range = protected[1].start..protected[1].end;
        apply(&mut protected, &[range]);
        assert_eq!(reading(&protected), "ナンヒャク");
        // 別の読み・未知語は変えない
        let mut other = tokens(&[
            ("何", "名詞,固有名詞,人名,姓", "カ"),
            ("百", NUMBER, "ヒャク"),
        ]);
        apply(&mut other, &[]);
        assert_eq!(reading(&other), "カヒャク");
    }

    #[test]
    fn one_word_nanibun_becomes_minutes_only_in_duration_frames() {
        const NOUN: &str = "名詞,一般,*,*";
        let minutes = ("何分", NOUN, "ナニブン");
        for (specs, expected) in [
            (
                &[minutes, ("も", "助詞,係助詞,*,*", "モ")][..],
                "ナンプンモ",
            ),
            (
                &[minutes, ("か", "助詞,副助詞／並立助詞／終助詞,*,*", "カ")][..],
                "ナンプンカ",
            ),
            (
                &[minutes, ("後", "名詞,副詞可能,*,*", "ゴ")][..],
                "ナンプンゴ",
            ),
            // 「何分にも」「何分の」と、後ろに何も続かない語は変えない
            (
                &[minutes, ("に", "助詞,格助詞,一般,*", "ニ")][..],
                "ナニブンニ",
            ),
            (
                &[minutes, ("の", "助詞,連体化,*,*", "ノ")][..],
                "ナニブンノ",
            ),
            (&[minutes][..], "ナニブン"),
            // 副詞の「何分」
            (
                &[
                    ("何分", "副詞,一般,*,*", "ナニブン"),
                    ("も", "助詞,係助詞,*,*", "モ"),
                ][..],
                "ナニブンモ",
            ),
        ] {
            let mut tokens = tokens(specs);
            apply(&mut tokens, &[]);
            assert_eq!(reading(&tokens), expected, "{specs:?}");
        }
        // 述語が続く並び（活用語は原形で照合する）
        let mut waiting = tokens(&[minutes, ("待っ", "動詞,自立,*,*", "マッ")]);
        waiting[1].base_form = Arc::from("待つ");
        apply(&mut waiting, &[]);
        assert_eq!(reading(&waiting), "ナンプンマッ");
        // 空白を挟む・保護された範囲
        let mut spaced = tokens(&[minutes, ("も", "助詞,係助詞,*,*", "モ")]);
        spaced[1].start += 1;
        spaced[1].end += 1;
        apply(&mut spaced, &[]);
        assert_eq!(reading(&spaced), "ナニブンモ");
        let mut protected = tokens(&[minutes, ("も", "助詞,係助詞,*,*", "モ")]);
        let range = protected[0].start..protected[0].end;
        apply(&mut protected, &[range]);
        assert_eq!(reading(&protected), "ナニブンモ");
    }

    #[test]
    fn the_following_counter_takes_its_sound_from_the_corrected_place() {
        for (place, place_reading, counter_surface, counter_reading, expected) in [
            ("百", "ヒャク", "本", "ホン", "ナンビャッポン"),
            ("千", "セン", "本", "ホン", "ナンゼンボン"),
            ("百", "ヒャク", "回", "カイ", "ナンビャッカイ"),
            ("十", "ジュウ", "本", "ホン", "ナンジュッポン"),
        ] {
            let mut tokens = tokens(&[
                ("何", NUMBER, "ナン"),
                (place, NUMBER, place_reading),
                (counter_surface, COUNTER, counter_reading),
            ]);
            apply(&mut tokens, &[]);
            super::super::apply_counter_readings(&mut tokens);
            assert_eq!(reading(&tokens), expected);
        }
    }
}
