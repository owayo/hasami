//! 多くの人数、専門家、心情、期間と判別できる近接語を調べる。

use super::{
    CASE_PARTICLE, COUNTER, Candidate, Correction, GENITIVE, NOUN, NUMBER, SAHEN, Token, fixed,
    subject_marker, verb,
};
use std::ops::Range;

const CROWD: Candidate = ("大勢", "大勢", NOUN, "オオゼイ");
const EXPERT: Candidate = ("大家", "大家", NOUN, "タイカ");
pub(super) const THOUGHTS: Candidate = ("心中", "心中", NOUN, "シンチュウ");
pub(super) const MONTH_SPAN: Candidate = ("一月", "一月", NOUN, "ヒトツキ");
const HOW_MANY: &[Candidate] = &[("何", "何", NUMBER, "ナン"), ("人", "人", COUNTER, "ニン")];

fn is_noun(token: &Token, words: &[&str]) -> bool {
    token.is_known_base_form()
        && token.pos.starts_with("名詞,")
        && words.contains(&token.surface.as_ref())
}

fn crowd(tokens: &[Token], i: usize) -> Option<Range<usize>> {
    let rest = &tokens[i + 1..];
    let len = match rest {
        [no, person, ..]
            if fixed(no, &["の"], GENITIVE)
                && is_noun(
                    person,
                    &[
                        "人",
                        "人々",
                        "人たち",
                        "学生",
                        "生徒",
                        "観客",
                        "参加者",
                        "見学者",
                        "コーチ",
                    ],
                ) =>
        {
            3
        }
        [action, ..] if verb(action, &["いる", "集う", "集まる", "訪れる"]) => 2,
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
        ("大勢", "タイセイ", NOUN, _) => Some((crowd(tokens, i)?, &[CROWD], 1)),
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
