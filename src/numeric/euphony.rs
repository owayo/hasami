//! 数詞の語尾と、後ろに続く位・助数詞の種類に応じた音便。
//! 「何」は「三」と同じ音便を使うため、和語読みの判定とは分ける。

use super::{Counter, Ending, has_reading, number_tails, replace_tail, set_readings};
use crate::lattice::Token;

fn geminate(token: &mut Token, e: Ending) -> bool {
    if token.reading.ends_with('ッ') && token.pronunciation.ends_with('ッ') {
        return true;
    }
    let replacement = match e {
        Ending::One => "イッ",
        Ending::Six => "ロッ",
        Ending::Eight => "ハッ",
        Ending::Ten => "ジュッ",
        Ending::Hundred => {
            // 三百本・六百本では、先に補正したビャク・ピャクの頭音を保持する。
            return replace_tail(token, &["ク"], "ッ", "ッ");
        }
        _ => return false,
    };
    replace_tail(token, number_tails(e), replacement, replacement)
}

/// 確認済みのH/P系列の頭だけを替え、票のヒョウ/ヒョー等の長音を保持する。
fn set_initial(token: &mut Token, initial: char) {
    let replace = |s: &str| {
        let first = s.chars().next().unwrap();
        if first == initial {
            s.to_owned()
        } else {
            format!("{initial}{}", &s[first.len_utf8()..])
        }
    };
    set_readings(
        token,
        &replace(&token.reading),
        &replace(&token.pronunciation),
    );
}

fn apply_initial_h(
    number: &mut Token,
    suffix: &mut Token,
    ending: Ending,
    plain: char,
    three: char,
    half: char,
) {
    match ending {
        Ending::One | Ending::Six | Ending::Eight | Ending::Ten | Ending::Hundred => {
            if geminate(number, ending) {
                set_initial(suffix, half);
            }
        }
        Ending::Three => set_initial(suffix, three),
        // 四拍・四票のH/Pや、未確認の千/万の選択は保持する。
        Ending::Four | Ending::Thousand | Ending::TenThousand => {}
        _ => set_initial(suffix, plain),
    }
}

/// 本・杯・匹・歩は促音の後に半濁音を使う。「歩」は三・千・万の後もポになる。
fn apply_h(
    number: &mut Token,
    suffix: &mut Token,
    ending: Ending,
    plain: &str,
    voiced: &str,
    half: &str,
) {
    let reading = match ending {
        Ending::One | Ending::Six | Ending::Eight | Ending::Ten | Ending::Hundred => {
            if !geminate(number, ending) {
                return;
            }
            half
        }
        Ending::Three | Ending::Thousand | Ending::TenThousand => voiced,
        _ => plain,
    };
    set_readings(suffix, reading, reading);
}

fn apply_minutes(number: &mut Token, suffix: &mut Token, ending: Ending, counter: Counter) {
    let half = match ending {
        Ending::One | Ending::Six | Ending::Eight | Ending::Ten | Ending::Hundred => {
            let changed = geminate(number, ending);
            // 促音化できない場合、「分」は元の読みを保ち、「分間」はフンカンに戻す。
            if !changed && matches!(counter, Counter::Minute) {
                return;
            }
            changed
        }
        Ending::Three | Ending::Four | Ending::Thousand | Ending::TenThousand => true,
        _ => false,
    };
    let reading = match (counter, half) {
        (Counter::MinuteSpan, true) => "プンカン",
        (Counter::MinuteSpan, false) => "フンカン",
        (_, true) => "プン",
        (_, false) if suffix.surface.as_ref() == "分" => "フン",
        // 仮名の「ぷん」は表記どおりの読みを残す。
        _ => return,
    };
    set_readings(suffix, reading, reading);
}

pub(super) fn apply(number: &mut Token, suffix: &mut Token, counter: Counter, e: Ending) {
    match counter {
        Counter::H {
            plain,
            voiced,
            half,
        } => apply_h(number, suffix, e, plain, voiced, half),
        Counter::Step => apply_h(number, suffix, e, "ホ", "ポ", "ポ"),
        Counter::K => {
            geminate(number, e);
        }
        Counter::UnvoicedH { plain, half, three } => {
            // 万票の放送用表と「千・万は三と同様」の規則から、この末尾だけBを選ぶ。
            if suffix.surface.as_ref() == "票"
                && matches!(e, Ending::Thousand | Ending::TenThousand)
                && has_reading(suffix, &["ヒョウ", "ヒョー"])
            {
                set_initial(suffix, 'ビ');
            } else if matches!(e, Ending::Thousand | Ending::TenThousand) {
                // 三の系列が確認できた語だけ延長し、元のB/P異読は保持する。
                if three
                    && suffix.reading.starts_with(plain)
                    && suffix.pronunciation.starts_with(plain)
                {
                    set_initial(suffix, half);
                }
            } else if e != Ending::Three || three {
                apply_initial_h(number, suffix, e, plain, half, half);
            }
        }
        Counter::VoicedH {
            plain,
            voiced,
            half,
        } => {
            if matches!(e, Ending::Three | Ending::Thousand | Ending::TenThousand) {
                if suffix.reading.starts_with(plain) && suffix.pronunciation.starts_with(plain) {
                    set_initial(suffix, voiced);
                }
            } else {
                apply_initial_h(number, suffix, e, plain, voiced, half);
            }
        }
        Counter::Ken => {
            if e == Ending::Three {
                set_readings(suffix, "ゲン", "ゲン");
            } else {
                geminate(number, e);
            }
        }
        Counter::MetricK => {
            // 一キロはイチ、八キロはハチ/ハッが併存。確実な六・十・百だけ補う。
            if matches!(e, Ending::Six | Ending::Ten | Ending::Hundred) {
                geminate(number, e);
            }
        }
        Counter::Soft | Counter::Trillion => {
            if matches!(e, Ending::One | Ending::Eight | Ending::Ten) {
                geminate(number, e);
            }
        }
        Counter::Box => {
            // 六・八にはハコ/パコの併存がある。ここでは十箱だけを補う。
            if e == Ending::Ten && geminate(number, e) {
                set_readings(suffix, "パコ", "パコ");
            }
        }
        Counter::Minute | Counter::MinuteSpan => apply_minutes(number, suffix, e, counter),
        Counter::Hundred => match e {
            Ending::Three => set_readings(suffix, "ビャク", "ビャク"),
            Ending::Six | Ending::Eight if geminate(number, e) => {
                set_readings(suffix, "ピャク", "ピャク");
            }
            _ => set_readings(suffix, "ヒャク", "ヒャク"),
        },
        Counter::Thousand => match e {
            Ending::Three => set_readings(suffix, "ゼン", "ゼン"),
            Ending::One | Ending::Eight | Ending::Ten => {
                if geminate(number, e) {
                    set_readings(suffix, "セン", "セン");
                }
            }
            _ => set_readings(suffix, "セン", "セン"),
        },
        Counter::Person => {
            if e == Ending::Four {
                replace_tail(number, number_tails(e), "ヨ", "ヨ");
            }
            set_readings(suffix, "ニン", "ニン");
        }
        Counter::Day | Counter::Hour => {
            let reading = match e {
                Ending::Four if matches!(counter, Counter::Hour) => Some("ヨ"),
                Ending::Seven => Some("シチ"),
                Ending::Nine => Some("ク"),
                _ => None,
            };
            if let Some(r) = reading {
                replace_tail(number, number_tails(e), r, r);
            }
            if matches!(counter, Counter::Day) {
                set_readings(suffix, "ニチ", "ニチ");
            }
        }
        // 「日間」は和語読みだけを共有し、十七日間などの普通読みを変えない。
        Counter::DaySpan | Counter::NativeTs | Counter::NativePair(_) | Counter::Plain => {}
    }
}
