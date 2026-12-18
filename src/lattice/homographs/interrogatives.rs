//! 疑問の「何」を、後ろに続く機能語でナンと読む構文。
//!
//! 「何」は た行・だ行・な行の音で始まる機能語の前でナンになる（何の・何でも・何だ・何と言う）。
//! 「何が」「何を」「何か」「何も」「何に」「何より」はナニのまま。対象は後続の語の表層形と品詞で
//! 決まる並びに限り、手段の「何で（切る）」・並立の「何と何」・比較の「何と比べる」には広げない。
//!
//! 「なん」は常用漢字表の本表にある「何」の訓（なに・なん）。

use super::{
    CASE_PARTICLE, Candidate, Correction, DEPENDENT_NOUN, GENITIVE, Token, VERB, fixed, verb,
};

const PRONOUN: &str = "名詞,代名詞,一般,*";
const WHAT: &[Candidate] = &[("何", "何", PRONOUN, "ナン")];
const ADVERBIAL_PARTICLE: &str = "助詞,副助詞,*,*";
const PHRASAL_PARTICLE: &str = "助詞,格助詞,連語,*";
const QUOTATIVE: &str = "助詞,格助詞,引用,*";
const BINDING_PARTICLE: &str = "助詞,係助詞,*,*";

/// 断定の助動詞「だ」の、指定した活用形の語か
fn copula(token: &Token, surface: &str, form: &str) -> bool {
    token.is_known
        && token.surface.as_ref() == surface
        && token.base_form.as_ref() == "だ"
        && token.pos.as_ref() == "助動詞,*,*,*"
        && token.conj_type.as_ref() == "特殊・ダ"
        && token.conj_form.as_ref() == form
}

/// 「何である」の「ある」（補助的な存在動詞。助動詞・動詞のどちらの解析でも受ける）
fn aru(token: &Token) -> bool {
    token.is_known
        && token.base_form.as_ref() == "ある"
        && matches!(
            token.surface.as_ref(),
            "ある" | "あり" | "あっ" | "あれ" | "あろ"
        )
        && (token.pos.as_ref() == "助動詞,*,*,*" || token.pos.starts_with("動詞,"))
}

/// 「何としても」の「し」
fn shi(token: &Token) -> bool {
    token.is_known
        && token.surface.as_ref() == "し"
        && token.base_form.as_ref() == "する"
        && token.pos.as_ref() == VERB
        && token.conj_form.as_ref() == "連用形"
}

/// 「何」（代名詞・ナニ）から始まる並びがナンと読む構文なら、選び直す範囲を返す
pub(super) fn correction(tokens: &[Token], i: usize) -> Option<Correction> {
    let len = match &tokens[i + 1..] {
        // 何の（ため）
        [no, ..] if fixed(no, &["の"], GENITIVE) || fixed(no, &["の"], CASE_PARTICLE) => 2,
        // 何でも・何だって
        [particle, ..] if fixed(particle, &["でも", "だって"], ADVERBIAL_PARTICLE) => 2,
        // 何という（名前）・何て（言う）
        [phrase, ..] if fixed(phrase, &["という", "て"], PHRASAL_PARTICLE) => 2,
        // 何なの・何なんだ
        [na, nominal, ..]
            if copula(na, "な", "体言接続")
                && (fixed(nominal, &["の", "ん"], DEPENDENT_NOUN)
                    || fixed(nominal, &["の"], "助詞,終助詞,*,*")) =>
        {
            3
        }
        // 何である
        [de, be, ..] if copula(de, "で", "連用形") && aru(be) => 3,
        // 何でもない・何でもよい（格助詞と係助詞に分かれた「でも」）
        [de, mo, ..]
            if fixed(de, &["で"], CASE_PARTICLE) && fixed(mo, &["も"], BINDING_PARTICLE) =>
        {
            3
        }
        // 何と言う・何と呼ぶ（引用。並立・比較の「何と」は品詞と述語で外す）
        [to, say, ..]
            if (fixed(to, &["と"], QUOTATIVE) || fixed(to, &["と"], CASE_PARTICLE))
                && verb(say, &["言う", "いう", "云う", "申す", "呼ぶ"]) =>
        {
            3
        }
        // 何としても
        [to, do_, te, mo, ..]
            if fixed(to, &["と"], CASE_PARTICLE)
                && shi(do_)
                && fixed(te, &["て"], "助詞,接続助詞,*,*")
                && fixed(mo, &["も"], BINDING_PARTICLE) =>
        {
            5
        }
        _ => return None,
    };
    Some((i..i + len, WHAT, 1))
}
