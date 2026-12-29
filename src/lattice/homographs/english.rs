//! 語頭が大文字の Customer に、顧客を表す英単語の読みを当てる。
//! 辞書に大文字の項目を足すと Customers や CustomerID の途中にも一致するため、
//! 単語が完結する位置で、確認済みの分割・綴り読みだけを直す。

use super::{ContextualReadingContext, DictError, Dictionary, NOUN, Token, candidate_token};
use std::{ops::Range, sync::Arc};

fn identifier_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '＿' | '０'..='９' | 'Ａ'..='Ｚ' | 'ａ'..='ｚ')
}

fn whole_word(context: &ContextualReadingContext<'_>, start: usize, end: usize) -> bool {
    let (text, origin) = context.source();
    let Some((start, end)) = start.checked_sub(origin).zip(end.checked_sub(origin)) else {
        return false;
    };
    if text.get(start..end) != Some("Customer")
        || text[..start]
            .chars()
            .next_back()
            .is_some_and(identifier_char)
        || context.identifier_boundary(origin + start)
    {
        return false;
    }
    let mut suffix = text[end..].chars();
    match suffix.next() {
        Some(c) if identifier_char(c) => false,
        Some('.' | '-' | '/' | ':' | '\'' | '\\') => !suffix.next().is_some_and(identifier_char),
        _ => true,
    }
}

pub(super) fn customer(
    out: &mut Vec<Token>,
    i: usize,
    dict: &Dictionary,
    protected: &[Range<usize>],
    context: &mut ContextualReadingContext<'_>,
) -> Result<bool, DictError> {
    let first = &out[i];
    let start = first.start;
    let Some(end) = start.checked_add("Customer".len()) else {
        return Ok(false);
    };
    if !whole_word(context, start, end) || crate::numeric::overlaps_protected(protected, start, end)
    {
        return Ok(false);
    }
    if first.surface.as_ref() == "Customer" {
        if first.end == end
            && !first.is_known
            && first.reading.as_ref() == "シーユーエスティーオーエムイーアール"
            && first.pronunciation == first.reading
        {
            let word = &mut out[i];
            word.pos = Arc::from(NOUN);
            word.reading = Arc::from("カスタマー");
            word.pronunciation = Arc::clone(&word.reading);
            context.record(word);
            return Ok(true);
        }
        return Ok(false);
    }
    let Some(suffix) = out.get(i + 1) else {
        return Ok(false);
    };
    if !first.is_known_base_form()
        || first.pos.as_ref() != NOUN
        || first.reading.as_ref() != "カスタム"
        || first.pronunciation.as_ref() != "カスタム"
        || first.end != suffix.start
        || suffix.end != end
        || !suffix.is_known
        || suffix.surface.as_ref() != "er"
        || suffix.base_form.as_ref() != "ER"
        || suffix.pos.as_ref() != "名詞,固有名詞,一般,*"
        || suffix.reading.as_ref() != "イーアール"
        || suffix.pronunciation != suffix.reading
    {
        return Ok(false);
    }
    // 小文字の同一語が辞書にあるときだけ、元の品詞・原形・コストを使って連結する。
    let Some(mut word) = candidate_token(
        dict,
        ("customer", "customer", NOUN, "カスタマー"),
        start,
        "",
    )?
    else {
        return Ok(false);
    };
    word.surface = Arc::from("Customer");
    context.record(&word);
    out.splice(i..i + 2, [word]);
    Ok(true)
}
