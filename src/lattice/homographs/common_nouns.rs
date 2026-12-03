//! 人数・上下関係・仕分け・専門家・心情・期間を示す近接語を調べる。

use super::{
    CASE_PARTICLE, COUNTER, Candidate, Correction, GENITIVE, NOUN, NUMBER, SAHEN, Token, fixed,
    subject_marker, verb,
};
use std::ops::Range;

const PRONOUN: &str = "名詞,代名詞,一般,*";
const WHAT: Candidate = ("何", "何", PRONOUN, "ナン");
const CROWD: Candidate = ("大勢", "大勢", NOUN, "オオゼイ");
const JUNIOR: Candidate = ("目下", "目下", NOUN, "メシタ");
pub(super) const NEW_CUSTOMER: Candidate = ("一見", "一見", NOUN, "イチゲン");
const HUMBLE: Candidate = ("下手", "下手", "名詞,形容動詞語幹,*,*", "シタテ");
const SHIMOTE: Candidate = ("下手", "下手", NOUN, "シモテ");
const UPWARD: Candidate = ("上方", "上方", NOUN, "ジョウホウ");
const SORTING: Candidate = ("分別", "分別", SAHEN, "ブンベツ");
const EXPERT: Candidate = ("大家", "大家", NOUN, "タイカ");
pub(super) const THOUGHTS: Candidate = ("心中", "心中", NOUN, "シンチュウ");
pub(super) const MONTH_SPAN: Candidate = ("一月", "一月", NOUN, "ヒトツキ");
const HOW_MANY: &[Candidate] = &[("何", "何", NUMBER, "ナン"), ("人", "人", COUNTER, "ニン")];

fn is_noun(token: &Token, words: &[&str]) -> bool {
    token.is_known_base_form()
        && token.pos.starts_with("名詞,")
        && words.contains(&token.surface.as_ref())
}

fn crowd_member(token: &Token) -> bool {
    if token.surface.as_ref() == "人たち" {
        return token.is_known
            && token.is_uninflected()
            && matches!(token.base_form.as_ref(), "人達" | "人たち")
            && token.pos.as_ref() == NOUN
            && token.reading.as_ref() == "ヒトタチ";
    }
    is_noun(
        token,
        &[
            "人",
            "人々",
            "人達",
            "顧客",
            "学生",
            "生徒",
            "観客",
            "参加者",
            "見学者",
            "コーチ",
        ],
    )
}

fn crowd(tokens: &[Token], i: usize) -> Option<Range<usize>> {
    let rest = &tokens[i + 1..];
    let len = match rest {
        [no, person, ..] if fixed(no, &["の"], GENITIVE) && crowd_member(person) => 3,
        [action, ..] if verb(action, &["いる", "集う", "集まる", "訪れる"]) => 2,
        [no, front, de, ..]
            if fixed(no, &["の"], GENITIVE)
                && is_noun(front, &["前"])
                && fixed(de, &["で"], CASE_PARTICLE) =>
        {
            4
        }
        [de, action, ..]
            if fixed(de, &["で"], CASE_PARTICLE)
                && verb(action, &["見る", "集まる", "話し合う", "出かける"]) =>
        {
            3
        }
        _ => {
            let prior = i.checked_sub(1)?;
            return is_noun(&tokens[prior], &["その他"]).then_some(prior..i + 1);
        }
    };
    Some(i..i + len)
}

/// 「ている間に」の期間と「人々の間で広がる」の範囲。引用した集団名の外側だけを書き換える。
pub(super) fn interval(tokens: &[Token], i: usize) -> Option<Range<usize>> {
    let before = &tokens[..i];
    let after = &tokens[i + 1..];
    match (before, after) {
        ([.., te, iru], [ni, ..])
            if fixed(te, &["て", "で"], "助詞,接続助詞,*,*")
                && iru.is_known
                && iru.surface.as_ref() == "いる"
                && iru.base_form.as_ref() == "いる"
                && iru.pos.as_ref() == "動詞,非自立,*,*"
                && iru.conj_form.as_ref() == "基本形"
                && fixed(ni, &["に"], CASE_PARTICLE) =>
        {
            Some(i - 2..i + 2)
        }
        ([prefix @ .., no], [de, spread, ..])
            if fixed(no, &["の"], GENITIVE)
                && fixed(de, &["で"], CASE_PARTICLE)
                && verb(spread, &["広がる", "広まる"]) =>
        {
            let (group, quoted) = match prefix {
                [.., group, close]
                    if fixed(close, &["」", "』"], "記号,括弧閉,*,*")
                        && group.end == close.start
                        && close.end == no.start =>
                {
                    (group, true)
                }
                [.., group] => (group, false),
                [] => return None,
            };
            is_noun(
                group,
                &[
                    "人々",
                    "学生",
                    "生徒",
                    "子供",
                    "子ども",
                    "若者",
                    "住民",
                    "同僚",
                    "仲間",
                    "界隈",
                ],
            )
            .then_some(if quoted { i - 1 } else { i - 2 }..i + 3)
        }
        _ => None,
    }
}

/// 「設問 12 次の例」の番号と「次」を区別する。「二次の方程式」などの次数は保つ。
fn follows_exercise_number(tokens: &[Token], i: usize) -> bool {
    let Some((last, rest)) = tokens[..i].split_last() else {
        return false;
    };
    let numeral = |t: &Token| {
        t.pos.as_ref() == NUMBER
            && t.surface.chars().all(|c| {
                c.is_ascii_digit()
                    || ('０'..='９').contains(&c)
                    || "〇零一二三四五六七八九十".contains(c)
            })
    };
    if last.end >= tokens[i].start || !numeral(last) {
        return false;
    }
    let mut start = last.start;
    for t in rest.iter().rev() {
        if !numeral(t) {
            return is_noun(t, &["問題", "設問", "問"]);
        }
        if t.end != start {
            return false;
        }
        start = t.start;
    }
    false
}

pub(super) fn correction(tokens: &[Token], i: usize) -> Option<Correction> {
    let word = &tokens[i];
    if !word.is_known_base_form() {
        return None;
    }
    let before = &tokens[..i];
    let after = &tokens[i + 1..];
    match (
        word.surface.as_ref(),
        word.reading.as_ref(),
        word.pos.as_ref(),
        after,
    ) {
        ("今", "コン", "接頭詞,名詞接続,*,*", [topic, no, ..])
            if fixed(topic, &["話題"], NOUN) && fixed(no, &["の"], GENITIVE) =>
        {
            Some((i..i + 3, &[("今", "今", "名詞,副詞可能,*,*", "イマ")], 1))
        }
        ("次", "ジ", COUNTER, [no, following @ ..])
            if fixed(no, &["の"], GENITIVE) && follows_exercise_number(tokens, i) =>
        {
            let length = match following {
                [item, ..] if is_noun(item, &["例", "図", "説明", "項目", "文", "質問"]) => {
                    3
                }
                [a, to, b, ..]
                    if a.surface.as_ref() == "A"
                        && fixed(to, &["と"], "助詞,並立助詞,*,*")
                        && b.surface.as_ref() == "B" =>
                {
                    5
                }
                _ => return None,
            };
            Some((i..i + length, &[("次", "次", NOUN, "ツギ")], 1))
        }
        ("何", "ナニ", PRONOUN, [copula, ..])
            if copula.is_known
                && copula.pos.as_ref() == "助動詞,*,*,*"
                && matches!(
                    (
                        copula.base_form.as_ref(),
                        copula.conj_type.as_ref(),
                        copula.surface.as_ref()
                    ),
                    ("です", "特殊・デス", "です" | "でし" | "でしょ")
                        | ("だ", "特殊・ダ", "だ" | "だっ" | "だろ")
                ) =>
        {
            Some((i..i + 2, &[WHAT], 1))
        }
        ("一見", "イッケン", "副詞,一般,*,*" | SAHEN, [customer, ..])
            if fixed(customer, &["客"], NOUN) =>
        {
            Some((i..i + 2, &[NEW_CUSTOMER], 1))
        }
        ("一見", "イッケン", SAHEN, [no, customer, ..])
            if fixed(no, &["の"], GENITIVE) && fixed(customer, &["客", "お客"], NOUN) =>
        {
            Some((i..i + 3, &[NEW_CUSTOMER], 1))
        }
        ("下手", "ヘタ", "名詞,形容動詞語幹,*,*", [ni, action, ..])
            if fixed(ni, &["に"], "助詞,副詞化,*,*") && verb(action, &["出る"]) =>
        {
            if let Some(start) = stage_side_start(before) {
                Some((start..i + 3, &[SHIMOTE], 1))
            } else {
                Some((i..i + 3, &[HUMBLE], 1))
            }
        }
        ("下手", "ヘタ", "名詞,形容動詞語幹,*,*", [from, ..])
            if fixed(from, &["から"], CASE_PARTICLE) =>
        {
            Some((stage_side_start(before)?..i + 2, &[SHIMOTE], 1))
        }
        ("上方", "カミガタ", NOUN, [motion, ..]) if fixed(motion, &["移動"], SAHEN) => {
            Some((i..i + 2, &[UPWARD], 1))
        }
        ("大勢", "タイセイ", NOUN, _) => Some((crowd(tokens, i)?, &[CROWD], 1)),
        ("目下", "モッカ", "名詞,副詞可能,*,*", [no, person, from, senior, ..])
            if fixed(no, &["の"], GENITIVE)
                && fixed(person, &["人"], NOUN)
                && fixed(from, &["から"], CASE_PARTICLE)
                && fixed(senior, &["目上"], NOUN) =>
        {
            Some((i..i + 5, &[JUNIOR], 1))
        }
        ("目下", "モッカ", "名詞,副詞可能,*,*", _) => {
            let [.., senior, sep] = before else {
                return None;
            };
            let separator = |t: &Token| {
                fixed(t, &["・"], "記号,一般,*,*") || fixed(t, &[",", "、"], "記号,読点,*,*")
            };
            (fixed(senior, &["目上"], NOUN)
                && separator(sep)
                && after
                    .first()
                    .is_some_and(|t| separator(t) && t.surface == sep.surface))
            .then_some((i - 2..i + 2, &[JUNIOR], 1))
        }
        ("分別", "フンベツ", SAHEN, _) => {
            let [.., material, link] = before else {
                return None;
            };
            (is_noun(
                material,
                &[
                    "ごみ",
                    "ゴミ",
                    "資源ごみ",
                    "資源ゴミ",
                    "紙",
                    "古紙",
                    "段ボール",
                    "レシート",
                    "空き缶",
                    "びん",
                    "ペットボトル",
                ],
            ) && (fixed(link, &["の"], GENITIVE) || fixed(link, &["を"], CASE_PARTICLE)))
            .then_some((i - 2..i + 1, &[SORTING], 1))
        }
        ("大家", "オオヤ", NOUN, _) => {
            let [.., discipline, no] = before else {
                return None;
            };
            (is_noun(
                discipline,
                &[
                    "心理学",
                    "歴史学",
                    "物理学",
                    "戦略論",
                    "版画",
                    "書道",
                    "日本画",
                ],
            ) && fixed(no, &["の"], GENITIVE))
            .then_some((i - 2..i + 1, &[EXPERT], 1))
        }
        ("心中", "シンジュウ", SAHEN, [particle, feeling, ..])
            if (subject_marker(particle)
                && fixed(feeling, &["穏やか", "複雑"], "名詞,形容動詞語幹,*,*"))
                || (fixed(particle, &["を"], CASE_PARTICLE)
                    && verb(feeling, &["察する", "推し量る"])) =>
        {
            Some((i..i + 3, &[THOUGHTS], 1))
        }
        ("一月", "イチガツ", "名詞,副詞可能,*,*", [span, next, ..]) => {
            let duration = (fixed(span, &["ほど"], "助詞,副助詞,*,*")
                && (verb(next, &["待つ", "かかる", "経つ"]) || is_noun(next, &["のち", "後"])))
                || (is_noun(span, &["前"])
                    && (fixed(next, &["に"], CASE_PARTICLE) || fixed(next, &["の"], GENITIVE)));
            // 「十一月前」「二〇二六年一月前」のように前の数字・年と続くときは月名を保つ。
            let calendar = before.last().is_some_and(|t| {
                t.end == word.start && (t.pos.as_ref() == NUMBER || t.surface.ends_with('年'))
            });
            (duration && !calendar).then_some((i..i + 3, &[MONTH_SPAN], 1))
        }
        ("何人", "ナニビト" | "ナンピト", NOUN, [mo, tail, ..])
            if fixed(mo, &["も"], "助詞,係助詞,*,*") =>
        {
            if fixed(tail, &["の"], GENITIVE) {
                return Some((i..i + 3, HOW_MANY, 1));
            }
            let [.., successive, to] = before else {
                return None;
            };
            (successive.is_known_base_form()
                && successive.surface.as_ref() == "次々"
                && to.is_known_base_form()
                && to.surface.as_ref() == "と"
                && to.pos.starts_with("助詞,"))
            .then_some((i - 2..i + 2, HOW_MANY, 1))
        }
        _ => None,
    }
}

/// 「舞台の下手」か、舞台を明示して上手から下手への移動を述べる場合の開始位置。
fn stage_side_start(before: &[Token]) -> Option<usize> {
    let [prefix @ .., noun, particle] = before else {
        return None;
    };
    if fixed(noun, &["舞台"], NOUN) && fixed(particle, &["の"], GENITIVE) {
        return Some(prefix.len());
    }
    if !is_noun(noun, &["上手"]) || !fixed(particle, &["から"], CASE_PARTICLE) {
        return None;
    }
    let location = match prefix {
        [rest @ .., topic] if fixed(topic, &["は"], "助詞,係助詞,*,*") => rest,
        _ => prefix,
    };
    let [start @ .., stage, link] = location else {
        return None;
    };
    (fixed(stage, &["舞台"], NOUN)
        && (fixed(link, &["で"], CASE_PARTICLE) || fixed(link, &["の"], GENITIVE)))
    .then_some(start.len())
}
