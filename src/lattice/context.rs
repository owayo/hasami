//! 一度の解析で補正の段が共有する文脈（元の入力・絶対位置・引用の範囲・補正した範囲の記録）。
//!
//! 引用の範囲は、数量・暦の下調べと読みの補正の両方が、引用の中の語を構文の根拠にしないために使う。

use super::Token;
use std::ops::Range;

/// 一度の解析の元入力と、その入力に対応する絶対バイト位置。
/// 全文解析・文別解析では元全文とorigin=0、独立Workspaceではその一入力とoffset。
/// 引用の範囲は必要になったときだけ全文から一度索引を作り、別の解析には持ち越さない。
#[derive(Default)]
pub(crate) struct ContextualReadingContext<'a> {
    input: &'a str,
    origin: usize,
    spans: Option<&'a mut Vec<crate::ContextualReadingSpan>>,
    pub(super) quote_ranges: Option<Vec<Range<usize>>>,
}

impl<'a> ContextualReadingContext<'a> {
    pub(crate) fn new(
        input: &'a str,
        origin: usize,
        spans: Option<&'a mut Vec<crate::ContextualReadingSpan>>,
    ) -> Self {
        Self {
            input,
            origin,
            spans,
            quote_ranges: None,
        }
    }

    pub(crate) fn source(&self) -> (&'a str, usize) {
        (self.input, self.origin)
    }

    pub(crate) fn unquoted(&mut self, range: &Range<usize>) -> bool {
        let Some((start, end)) = range
            .start
            .checked_sub(self.origin)
            .zip(range.end.checked_sub(self.origin))
        else {
            return false;
        };
        if self.input.get(start..end).is_none() {
            return false;
        }
        let ranges = self
            .quote_ranges
            .get_or_insert_with(|| quotation_ranges(self.input));
        let index = ranges.partition_point(|r| r.end <= start);
        !ranges
            .get(index)
            .is_some_and(|r| r.start < end && start < r.end)
    }

    pub(crate) fn record(&mut self, token: &Token) {
        if let Some(spans) = self.spans.as_deref_mut() {
            let span = crate::ContextualReadingSpan {
                start: token.start,
                end: token.end,
                pronunciation: token.pronunciation.to_string(),
            };
            spans.push(span);
        }
    }

    pub(super) fn identifier_boundary(&self, absolute_start: usize) -> bool {
        let Some(relative_start) = absolute_start.checked_sub(self.origin) else {
            return false;
        };
        let Some(prefix) = self.input.get(..relative_start) else {
            return false;
        };
        let fold = |c: char| {
            if ('！'..='～').contains(&c) {
                char::from_u32(c as u32 - 0xfee0).unwrap()
            } else {
                c
            }
        };
        // 直結するID区切りの列と、その左の一文字だけを見る。
        // 和文句点・空白・引用を越えず、入力先頭までの走査もしない。
        let mut separator = false;
        for c in prefix.chars().rev().map(fold) {
            if matches!(c, '-' | '.' | '/' | ':' | '_') {
                separator = true;
            } else {
                return separator && c.is_ascii_alphanumeric();
            }
        }
        false
    }
}

/// 外側の範囲だけを保持し、未閉鎖の引用は末尾まで保護する。
pub(crate) fn quotation_ranges(input: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut stack = Vec::new();
    let mut start = 0;
    let mut escaped = false;
    let mut previous = None;
    let mut chars = input.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let before = previous;
        previous = Some(c);
        if c == '\\' {
            escaped = !escaped;
            continue;
        }
        let escaped_quote = escaped && !stack.is_empty() && matches!(c, '\'' | '"' | '`');
        escaped = false;
        if escaped_quote {
            continue;
        }
        if c == '\''
            && before.is_some_and(|c: char| c.is_ascii_alphanumeric())
            && chars.peek().is_some_and(|(_, c)| c.is_ascii_alphanumeric())
        {
            continue;
        }
        if stack
            .last()
            .is_some_and(|&close| close == c || close == '〟' && c == '〞')
        {
            stack.pop();
            if stack.is_empty() {
                ranges.push(start..i + c.len_utf8());
            }
            continue;
        }
        let close = if matches!(c, '\'' | '"' | '`') {
            Some(c)
        } else {
            crate::sentence::closing_bracket(c)
        };
        if let Some(close) = close {
            if stack.is_empty() {
                start = i;
            }
            stack.push(close);
        }
    }
    if !stack.is_empty() {
        ranges.push(start..input.len());
    }
    ranges
}
