//! 人数・日数などの和語読み。数詞列全体を確認してから、末尾の数詞と助数詞だけを直す。

use super::{
    Counter, Ending, has_reading, joined_readings, number_tails, numeral_value, pos_has,
    replace_tail, set_readings,
};
use crate::lattice::Token;

/// 「二十日」は数詞全体を替え、「二十四日」は語尾だけを替えて「ニジュウ」を残す。
enum NativeReading {
    Whole(&'static str),
    Tail(&'static str, &'static str),
}

/// 和語の対象になる小さい数の標準形。全体と各トークンを照合し、別読みの接頭部も守る。
fn small_readings(value: u64) -> &'static [&'static str] {
    match value {
        0 => &["ゼロ", "レイ"],
        1 => &["イチ"],
        2 => &["ニ"],
        3 => &["サン"],
        4 => &["ヨン", "シ"],
        5 => &["ゴ"],
        6 => &["ロク"],
        7 => &["ナナ", "シチ"],
        8 => &["ハチ"],
        9 => &["キュウ", "キュー", "ク"],
        10 => &["ジュウ", "ジュー"],
        14 => &["ジュウヨン", "ジュウシ", "ジューヨン", "ジューシ"],
        20 => &["ニジュウ", "ニジュー"],
        24 => &["ニジュウヨン", "ニジュウシ", "ニジューヨン", "ニジューシ"],
        _ => &[],
    }
}

fn standard_native_run(tokens: &[Token], value: u64) -> bool {
    if let [number] = tokens {
        return has_reading(number, small_readings(value));
    }
    if !tokens.iter().all(|t| {
        numeral_value(std::iter::once(t.surface.as_ref()))
            .is_some_and(|n| has_reading(t, small_readings(n)))
    }) {
        return false;
    }
    let (reading, pronunciation) = joined_readings(tokens);
    let allowed = small_readings(value);
    allowed.contains(&reading.as_str()) && allowed.contains(&pronunciation.as_str())
}

fn day_reading(
    tokens: &[Token],
    start: usize,
    end: usize,
    counter: Counter,
    ending: Ending,
) -> Option<NativeReading> {
    let run = &tokens[start..end];
    let value = numeral_value(run.iter().map(|t| t.surface.as_ref()))?;
    if !standard_native_run(run, value) {
        return None;
    }
    // 日間はすべて、日は二十日のときだけ識別子や序数との隣接を調べる。
    if (matches!(counter, Counter::DaySpan) || value == 20)
        && adjacent_identifier_or_ordinal(tokens, start, end)
    {
        return None;
    }
    if value == 20 {
        // 二 / 十と分かれた列の末尾だけを替えると「ニハツカ」になる。
        let [number] = run else { return None };
        let supported = match number.surface.as_ref() {
            "20" => true,
            // 漢数字と全角数字では合成済みの数詞に限る。
            "二十" => !number.is_known,
            "２０" => !number.is_known && number.base_form == number.surface,
            _ => false,
        };
        return supported.then_some(NativeReading::Whole("ハツ"));
    }
    // 位のない「1 / 4」はまだ位取りの読みではない。十四・二十四は十を含む列に限定する。
    if run.len() != 1 && !run.iter().any(|t| t.surface.contains('十')) {
        return None;
    }
    if value <= 10 {
        let last = run.last()?;
        if !has_reading(last, number_tails(ending)) {
            return None;
        }
    }
    let (reading, pronunciation) = match value {
        2 => ("フツ", "フツ"),
        3 => ("ミッ", "ミッ"),
        4 | 14 | 24 => ("ヨッ", "ヨッ"),
        5 => ("イツ", "イツ"),
        6 => ("ムイ", "ムイ"),
        7 => ("ナノ", "ナノ"),
        8 => ("ヨウ", "ヨー"),
        9 => ("ココノ", "ココノ"),
        10 if ending == Ending::Ten => ("トオ", "トー"),
        _ => return None,
    };
    Some(NativeReading::Tail(reading, pronunciation))
}

/// 数詞列の直前の語が隣接する識別子か「第」か、助数詞の直後の語が隣接する識別子か
///
/// `start` は数詞列の先頭、`counter` は助数詞（日・日間）の位置。識別子は英字（ASCII・全角）か
/// ASCII の `_` を含む語。型番・変数名・序数の一部を、暦日や日数の和語の読みにしない。
fn adjacent_identifier_or_ordinal(tokens: &[Token], start: usize, counter: usize) -> bool {
    let identifier = |t: &Token| {
        t.surface
            .chars()
            .any(|c| c.is_ascii_alphabetic() || matches!(c, 'Ａ'..='Ｚ' | 'ａ'..='ｚ' | '_'))
    };
    start.checked_sub(1).is_some_and(|i| {
        tokens[i].end == tokens[start].start
            && (identifier(&tokens[i]) || tokens[i].surface.as_ref() == "第")
    }) || tokens
        .get(counter + 1)
        .is_some_and(|t| tokens[counter].end == t.start && identifier(t))
}

fn reading(
    tokens: &[Token],
    start: usize,
    i: usize,
    counter: Counter,
    ending: Ending,
) -> Option<(NativeReading, &'static str)> {
    let suffix = match counter {
        Counter::Day | Counter::DaySpan => {
            let day = day_reading(tokens, start, i, counter, ending)?;
            let suffix = if matches!(counter, Counter::Day) {
                "カ"
            } else {
                "カカン"
            };
            return Some((day, suffix));
        }
        Counter::Person => "リ",
        Counter::NativeTs => "ツ",
        Counter::Box => "ハコ",
        Counter::NativePair(tail) => tail,
        _ => return None,
    };

    // 二十一人・二十一箱など、数詞列の末尾だけを和語にしない。
    let [number] = &tokens[start..i] else {
        return None;
    };
    let value = numeral_value(std::iter::once(number.surface.as_ref()))?;
    if matches!(counter, Counter::Person) {
        if !has_reading(number, number_tails(ending)) {
            return None;
        }
    } else if start.checked_sub(1).is_some_and(|j| {
        tokens[j].end == number.start
            && tokens[j].surface.as_ref() == "第"
            && pos_has(&tokens[j].pos, "接頭詞,数接続")
    }) || !has_reading(number, small_readings(value))
    {
        return None;
    }

    let prefix = match (counter, value) {
        (_, 1) => "ヒト",
        (_, 2) => "フタ",
        (Counter::NativeTs, 3) => "ミッ",
        (Counter::NativeTs, 4) => "ヨッ",
        (Counter::NativeTs, 5) => "イツ",
        (Counter::NativeTs, 6) => "ムッ",
        (Counter::NativeTs, 7) => "ナナ",
        (Counter::NativeTs, 8) => "ヤッ",
        (Counter::NativeTs, 9) => "ココノ",
        _ => return None,
    };
    Some((NativeReading::Whole(prefix), suffix))
}

/// 和語読みを選んだときは、通常の音便を重ねて適用しない。
pub(super) fn apply(
    tokens: &mut [Token],
    start: usize,
    i: usize,
    counter: Counter,
    ending: Ending,
) -> bool {
    let Some((reading, suffix)) = reading(tokens, start, i, counter, ending) else {
        return false;
    };
    let number = &mut tokens[i - 1];
    match reading {
        NativeReading::Whole(prefix) => set_readings(number, prefix, prefix),
        NativeReading::Tail(r, p) => {
            if !replace_tail(number, number_tails(ending), r, p) {
                return false;
            }
        }
    }
    set_readings(&mut tokens[i], suffix, suffix);
    true
}
