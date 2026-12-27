//! 数量の合成と音便の補正で共有する、位・助数詞の判定。
//! 品詞ごとに表層形と読み・発音を照合し、適用できる音便の系列を返す。

use super::{has_reading, pos_has};
use crate::lattice::Token;

#[derive(Clone, Copy)]
pub(super) enum Counter {
    H {
        plain: &'static str,
        voiced: &'static str,
        half: &'static str,
    },
    /// 「三拍」は濁音にせず半濁音にする。本・匹・杯・遍とは別の系列。
    UnvoicedH {
        plain: char,
        half: char,
        three: bool,
    },
    VoicedH {
        plain: char,
        voiced: char,
        half: char,
    },
    Ken,
    MetricK,
    Plain,
    K,
    Soft,
    Step,
    NativeTs,
    Box,
    NativePair(&'static str),
    Minute,
    MinuteSpan,
    Hundred,
    Thousand,
    Person,
    Day,
    DaySpan,
    Hour,
    Trillion,
}

fn known_counter_form(token: &Token, readings: &[&str]) -> bool {
    token.is_known_base_form() && has_reading(token, readings)
}

pub(super) fn classify(token: &Token) -> Option<Counter> {
    if pos_has(&token.pos, "名詞,数") {
        return match token.surface.as_ref() {
            "百" if has_reading(token, &["ヒャク", "ビャク", "ピャク"]) => {
                Some(Counter::Hundred)
            }
            "千" if has_reading(token, &["セン", "ゼン"]) => Some(Counter::Thousand),
            "兆" if has_reading(token, &["チョウ", "チョー"]) => Some(Counter::Trillion),
            _ => None,
        };
    }
    let suffix = pos_has(&token.pos, "名詞,接尾,助数詞");
    let noun = pos_has(&token.pos, "名詞,一般");
    if (suffix || noun)
        && let Some(unit) = metric_unit(token)
    {
        return Some(unit);
    }

    // 都・府・県は既知の地域接尾辞でも助数詞と同じ読みを使う。
    if suffix
        || (token.is_known
            && matches!(token.surface.as_ref(), "都" | "府" | "県")
            && pos_has(&token.pos, "名詞,接尾,地域"))
    {
        return suffix_counter(token);
    }

    // 助数詞以外の品詞で選ばれた語は、次の組み合わせだけを認める。
    match token.surface.as_ref() {
        "号" if pos_has(&token.pos, "名詞,接尾,一般") && has_reading(token, &["ゴウ", "ゴー"]) => {
            Some(Counter::Plain)
        }
        "国" if pos_has(&token.pos, "名詞,接尾,一般") && known_counter_form(token, &["コク"]) => {
            Some(Counter::K)
        }
        // IPAdic の「つ」は文語の助動詞にもなる。数詞との直結は補正時に確かめる。
        "つ" if pos_has(&token.pos, "助動詞")
            && matches!(token.conj_type.as_ref(), "文語・ツ" | "下二・タ行")
            && token.conj_form.as_ref() == "基本形" =>
        {
            suffix_counter(token)
        }
        "章" if noun => suffix_counter(token),
        "回転" if noun || pos_has(&token.pos, "名詞,サ変接続") => suffix_counter(token),
        "世紀" if noun && known_counter_form(token, &["セイキ"]) => Some(Counter::Soft),
        // 本塁打は数量の境界として使う。「本」の音便は適用しない。
        "本塁打"
            if noun && known_counter_form(token, &["ホンルイダ", "ボンルイダ", "ポンルイダ"]) =>
        {
            Some(Counter::Plain)
        }
        // IPAdic の未知語「ぷん」は仮名から補完した読みだけを認める。
        "ぷん" if noun && !token.is_known && has_reading(token, &["プン"]) => {
            Some(Counter::Minute)
        }
        _ => None,
    }
}

/// 既に単位の読みが付いている SI 略号。固有名詞は呼び出し側で除外する。
fn metric_unit(token: &Token) -> Option<Counter> {
    let (reading, kind) = match token.surface.as_ref() {
        "kg" | "㎏" | "㌕" => ("キログラム", Counter::MetricK),
        "km" | "㎞" | "㌖" => ("キロメートル", Counter::MetricK),
        "㌔" => ("キロ", Counter::MetricK),
        "cm" | "㎝" => ("センチメートル", Counter::Soft),
        "㌢" => ("センチ", Counter::Soft),
        _ => return None,
    };
    has_reading(token, &[reading]).then_some(kind)
}

fn suffix_counter(token: &Token) -> Option<Counter> {
    let h = |plain, voiced, half| {
        has_reading(token, &[plain, voiced, half]).then_some(Counter::H {
            plain,
            voiced,
            half,
        })
    };
    let unvoiced_h = |plain: &'static str,
                      pronunciation: &'static str,
                      half: &'static str,
                      half_pronunciation: &'static str| {
        // 読み・発音の長音差は保ち、ヒョウ/ヒョーを同じ系列として検査する。
        (has_reading(token, &[plain, pronunciation])
            || has_reading(token, &[half, half_pronunciation]))
        .then_some(Counter::UnvoicedH {
            plain: plain.chars().next().unwrap(),
            half: half.chars().next().unwrap(),
            three: true,
        })
    };
    match token.surface.as_ref() {
        "つ" if has_reading(token, &["ツ"]) => Some(Counter::NativeTs),
        "回転" if known_counter_form(token, &["カイテン"]) => Some(Counter::K),
        "割" if known_counter_form(token, &["ワリ"]) => Some(Counter::Plain),
        "代" if known_counter_form(token, &["ダイ"]) => Some(Counter::Plain),
        "回戦" if known_counter_form(token, &["カイセン"]) => Some(Counter::K),
        "本" => h("ホン", "ボン", "ポン"),
        "杯" => h("ハイ", "バイ", "パイ"),
        "匹" => h("ヒキ", "ビキ", "ピキ"),
        "遍" if has_reading(token, &["ヘン", "ベン", "ペン"]) => Some(Counter::VoicedH {
            plain: 'ヘ',
            voiced: 'ベ',
            half: 'ペ',
        }),
        "拍" | "泊" => unvoiced_h("ハク", "ハク", "パク", "パク"),
        "票" => unvoiced_h("ヒョウ", "ヒョー", "ピョウ", "ピョー"),
        // 三俵にはビョウ/ピョウが併存する。既に選ばれたB/Pは上書きしない。
        "俵" if has_reading(token, &["ヒョウ", "ヒョー"]) => Some(Counter::VoicedH {
            plain: 'ヒ',
            voiced: 'ビ',
            half: 'ピ',
        }),
        "発" => unvoiced_h("ハツ", "ハツ", "パツ", "パツ"),
        "筆" => unvoiced_h("ヒツ", "ヒツ", "ピツ", "ピツ"),
        "品" => unvoiced_h("ヒン", "ヒン", "ピン", "ピン"),
        "波" => unvoiced_h("ハ", "ハ", "パ", "パ"),
        "敗" => unvoiced_h("ハイ", "ハイ", "パイ", "パイ"),
        "服" if has_reading(token, &["フク", "プク"]) => Some(Counter::UnvoicedH {
            plain: 'フ',
            half: 'プ',
            three: false,
        }),
        "篇" | "編" if has_reading(token, &["ヘン", "ペン"]) => Some(Counter::UnvoicedH {
            plain: 'ヘ',
            half: 'ペ',
            three: false,
        }),
        "府" => unvoiced_h("フ", "フ", "プ", "プ"),
        // 図形の辺。一辺・三辺・六辺・八辺・十辺はペン
        "辺" if known_counter_form(token, &["ヘン", "ペン"]) => {
            unvoiced_h("ヘン", "ヘン", "ペン", "ペン")
        }
        "都" if has_reading(token, &["ト"]) => Some(Counter::Soft),
        "県" if has_reading(token, &["ケン"]) => Some(Counter::K),
        "軒" if has_reading(token, &["ケン"]) => Some(Counter::Ken),
        "校" if has_reading(token, &["コウ", "コー"]) => Some(Counter::K),
        "巻" if has_reading(token, &["カン"]) => Some(Counter::K),
        "課" if has_reading(token, &["カ"]) => Some(Counter::K),
        "機" if has_reading(token, &["キ"]) => Some(Counter::K),
        "石" if has_reading(token, &["コク"]) => Some(Counter::K),
        "か所" | "箇所" | "ヶ所" | "カ所" | "ヵ所" if has_reading(token, &["カショ"]) => {
            Some(Counter::K)
        }
        "回" if has_reading(token, &["カイ"]) => Some(Counter::K),
        "個" if has_reading(token, &["コ"]) => Some(Counter::K),
        "句" if has_reading(token, &["ク"]) => Some(Counter::K),
        "級" if has_reading(token, &["キュウ", "キュー"]) => Some(Counter::K),
        "件" if has_reading(token, &["ケン"]) => Some(Counter::K),
        "期" if has_reading(token, &["キ"]) => Some(Counter::K),
        "曲" if has_reading(token, &["キョク"]) => Some(Counter::K),
        "階" if has_reading(token, &["カイ"]) => Some(Counter::K),
        "項" if known_counter_form(token, &["コウ", "コー"]) => Some(Counter::K),
        "球" if known_counter_form(token, &["キュウ", "キュー"]) => Some(Counter::K),
        "戸" if known_counter_form(token, &["コ"]) => Some(Counter::K),
        "か月" | "カ月" | "ヶ月" | "ヵ月" if has_reading(token, &["カゲツ"]) => {
            Some(Counter::K)
        }
        "点" if has_reading(token, &["テン"]) => Some(Counter::Soft),
        "通" if has_reading(token, &["ツウ", "ツー"]) => Some(Counter::Soft),
        "冊" | "刷" if has_reading(token, &["サツ"]) => Some(Counter::Soft),
        "週" if has_reading(token, &["シュウ", "シュー"]) => Some(Counter::Soft),
        "週間" if has_reading(token, &["シュウカン", "シューカン"]) => {
            Some(Counter::Soft)
        }
        "周" if known_counter_form(token, &["シュウ", "シュー"]) => Some(Counter::Soft),
        "周年" if known_counter_form(token, &["シュウネン", "シューネン"]) => {
            Some(Counter::Soft)
        }
        "周忌" if known_counter_form(token, &["シュウキ", "シューキ"]) => {
            Some(Counter::Soft)
        }
        "社" if known_counter_form(token, &["シャ"]) => Some(Counter::Soft),
        "種" if known_counter_form(token, &["シュ"]) => Some(Counter::Soft),
        "章" if has_reading(token, &["ショウ", "ショー"]) => Some(Counter::Soft),
        "節" if has_reading(token, &["セツ"]) => Some(Counter::Soft),
        "頭" if has_reading(token, &["トウ", "トー"]) => Some(Counter::Soft),
        "着" if has_reading(token, &["チャク"]) => Some(Counter::Soft),
        "手" if known_counter_form(token, &["テ"]) => Some(Counter::Soft),
        "足" if has_reading(token, &["ソク"]) => Some(Counter::Soft),
        "歳" | "才" if has_reading(token, &["サイ"]) => Some(Counter::Soft),
        "歳児" if known_counter_form(token, &["サイジ"]) => Some(Counter::Soft),
        "棟" if has_reading(token, &["トウ", "トー"]) => Some(Counter::Soft),
        "体" if has_reading(token, &["タイ"]) => Some(Counter::Soft),
        "束" if has_reading(token, &["ソク"]) => Some(Counter::Soft),
        "隻" | "席" | "石" if has_reading(token, &["セキ"]) => Some(Counter::Soft),
        "勝" if has_reading(token, &["ショウ", "ショー"]) => Some(Counter::Soft),
        "戦" if has_reading(token, &["セン"]) => Some(Counter::Soft),
        "尺" if has_reading(token, &["シャク"]) => Some(Counter::Soft),
        "寸" if has_reading(token, &["スン"]) => Some(Counter::Soft),
        "センチ" | "センチメートル" if has_reading(token, &[token.surface.as_ref()]) => {
            Some(Counter::Soft)
        }
        "キロ" | "キログラム" | "キロメートル" if has_reading(token, &[token.surface.as_ref()]) => {
            Some(Counter::MetricK)
        }
        "箱" if has_reading(token, &["ハコ", "バコ", "パコ"]) => Some(Counter::Box),
        "皿" if has_reading(token, &["サラ"]) => Some(Counter::NativePair("サラ")),
        "束" if has_reading(token, &["タバ"]) => Some(Counter::NativePair("タバ")),
        "歩" if has_reading(token, &["ホ", "ポ"]) => Some(Counter::Step),
        "口" if has_reading(token, &["クチ", "グチ"]) => Some(Counter::NativePair("クチ")),
        "分" | "ぷん" if has_reading(token, &["フン", "プン"]) => Some(Counter::Minute),
        "分間" if known_counter_form(token, &["フンカン", "プンカン"]) => {
            Some(Counter::MinuteSpan)
        }
        "人" if has_reading(token, &["ニン", "リ"]) => Some(Counter::Person),
        "日" if has_reading(token, &["ニチ", "カ"]) => Some(Counter::Day),
        "日間" if token.is_known && has_reading(token, &["ニチカン"]) => {
            Some(Counter::DaySpan)
        }
        "時" if has_reading(token, &["ジ"]) => Some(Counter::Hour),
        "時間" if has_reading(token, &["ジカン"]) => Some(Counter::Hour),
        _ => None,
    }
}
