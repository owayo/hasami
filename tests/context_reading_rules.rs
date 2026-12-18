//! 機能語との並びで読みが決まる語・成句・数量の読みを、小さな辞書で確かめる。
//!
//! 各語は「誤読していた並び」と「同じ字で元の読みが正しい並び」を対にして置く。
//! 接続コストを持たない辞書なので、同じ表層の候補は単語コストの低い方が先に選ばれる。

use hasami::{Analyzer, DictEntry, dict::DictBuilder};

/// (表層形, 原形, 品詞, 読み, 発音, 活用型, 活用形, コスト)
type Row = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i16,
);

const NOUN: &str = "名詞,一般,*,*";
const SAHEN: &str = "名詞,サ変接続,*,*";
const NUMBER: &str = "名詞,数,*,*";
const COUNTER: &str = "名詞,接尾,助数詞,*";
const SUFFIX: &str = "名詞,接尾,一般,*";
const PRONOUN: &str = "名詞,代名詞,一般,*";
const ADVERBIAL: &str = "名詞,副詞可能,*,*";
const VERB: &str = "動詞,自立,*,*";
const AUXILIARY_VERB: &str = "動詞,非自立,*,*";
const ADJECTIVE: &str = "形容詞,自立,*,*";
const ADNOMINAL: &str = "連体詞,*,*,*";
const CASE: &str = "助詞,格助詞,一般,*";
const GENITIVE: &str = "助詞,連体化,*,*";
const TOPIC: &str = "助詞,係助詞,*,*";

/// 活用しない語（原形 = 表層形、発音 = 読み）
const fn word(surface: &'static str, pos: &'static str, reading: &'static str, cost: i16) -> Row {
    (surface, surface, pos, reading, reading, "", "", cost)
}

/// 基本形の用言
const fn base(surface: &'static str, pos: &'static str, reading: &'static str) -> Row {
    (surface, surface, pos, reading, reading, "活用", "基本形", 0)
}

const ROWS: &[Row] = &[
    // 助詞・記号
    word("の", GENITIVE, "ノ", 0),
    word("が", CASE, "ガ", 0),
    word("を", CASE, "ヲ", 0),
    word("に", CASE, "ニ", 0),
    word("で", CASE, "デ", 0),
    word("は", TOPIC, "ハ", 0),
    word("も", TOPIC, "モ", 0),
    word("でも", "助詞,副助詞,*,*", "デモ", -10),
    word("という", "助詞,格助詞,連語,*", "トイウ", 0),
    word("により", "助詞,格助詞,連語,*", "ニヨリ", -10),
    word("て", "助詞,接続助詞,*,*", "テ", 0),
    word("、", "記号,読点,*,*", "、", 0),
    // 疑問の「何」
    word("何", PRONOUN, "ナニ", 0),
    word("何", PRONOUN, "ナン", 5000),
    word("何分", NOUN, "ナニブン", -10),
    word("話", NOUN, "ハナシ", 0),
    word("名前", NOUN, "ナマエ", 0),
    // 数詞・助数詞・単位
    word("〇", NUMBER, "レイ", 0),
    word("一", NUMBER, "イチ", 0),
    word("二", NUMBER, "ニ", 0),
    word("三", NUMBER, "サン", 0),
    word("五", NUMBER, "ゴ", 0),
    word("九", NUMBER, "キュウ", 0),
    ("十", "十", NUMBER, "ジュウ", "ジュー", "", "", 0),
    word("百", NUMBER, "ヒャク", 0),
    word("千", NUMBER, "セン", 0),
    word("万", NUMBER, "マン", 0),
    word("億", NUMBER, "オク", 0),
    word("人", COUNTER, "ニン", 0),
    word("本", COUNTER, "ホン", 0),
    word("分", COUNTER, "フン", 0),
    word("時", COUNTER, "ジ", 0),
    word("歳", COUNTER, "サイ", 0),
    word("円", COUNTER, "エン", 0),
    word("ドル", COUNTER, "ドル", 0),
    word("社", COUNTER, "シャ", 0),
    (
        "周年",
        "周年",
        COUNTER,
        "シュウネン",
        "シューネン",
        "",
        "",
        0,
    ),
    ("球", "球", COUNTER, "キュウ", "キュー", "", "", 0),
    word("辺", COUNTER, "ヘン", 0),
    word("戸", COUNTER, "コ", 0),
    ("項", "項", COUNTER, "コウ", "コー", "", "", 0),
    word("国", SUFFIX, "コク", 0),
    word("世紀", NOUN, "セイキ", 0),
    word("年代", COUNTER, "ネンダイ", 0),
    (
        "十二分",
        "十二分",
        NOUN,
        "ジュウニブン",
        "ジューニブン",
        "",
        "",
        5000,
    ),
    // 機能的に使う名詞
    word("風", NOUN, "カゼ", 0),
    ("風", "風", SUFFIX, "フウ", "フー", "", "", 5000),
    word("こんな", ADNOMINAL, "コンナ", 0),
    word("間", NOUN, "マ", 0),
    word("間", ADVERBIAL, "アイダ", 5000),
    word("二人", NOUN, "フタリ", -10),
    word("節", NOUN, "フシ", 0),
    word("節", NOUN, "セツ", 5000),
    word("この", ADNOMINAL, "コノ", 0),
    word("竹", NOUN, "タケ", 0),
    word("種", NOUN, "タネ", 0),
    word("種", NOUN, "シュ", 5000),
    word("ある", ADNOMINAL, "アル", 0),
    word("問題", NOUN, "モンダイ", 0),
    (
        "上",
        "上",
        "名詞,接尾,副詞可能,*",
        "ジョウ",
        "ジョー",
        "",
        "",
        0,
    ),
    word("上", NOUN, "ウエ", 5000),
    word("下", SUFFIX, "カ", 0),
    word("下", NOUN, "シタ", 5000),
    word("一番", ADVERBIAL, "イチバン", -10),
    word("理論", NOUN, "リロン", 0),
    word("共", SUFFIX, "ドモ", 0),
    word("共", SUFFIX, "トモ", 5000),
    ("兄弟", "兄弟", NOUN, "キョウダイ", "キョーダイ", "", "", 0),
    word("私", PRONOUN, "ワタクシ", 0),
    ("相反", "相反", SAHEN, "ソウハン", "ソーハン", "", "", 0),
    word("相反", SAHEN, "アイハン", 5000),
    word("満", "名詞,固有名詞,人名,名", "ミツル", 0),
    word("持", SAHEN, "ジ", 0),
    (
        "放っ",
        "放つ",
        VERB,
        "ハナッ",
        "ハナッ",
        "五段・タ行",
        "連用タ接続",
        0,
    ),
    (
        "放っ",
        "放る",
        VERB,
        "ホウッ",
        "ホーッ",
        "五段・ラ行",
        "連用タ接続",
        5000,
    ),
    word("光", NOUN, "ヒカリ", 0),
    word("後", ADVERBIAL, "アト", 0),
    word("後", "名詞,非自立,副詞可能,*", "ノチ", 5000),
    (
        "後",
        "後",
        "接頭詞,名詞接続,*,*",
        "コウ",
        "コー",
        "",
        "",
        5000,
    ),
    word("後に", "副詞,一般,*,*", "ノチニ", 5000),
    word("判明", SAHEN, "ハンメイ", 0),
    word("年度", NOUN, "ネンド", 0),
    word("家康", "名詞,固有名詞,人名,名", "イエヤス", 0),
    // 複合語の後ろの要素
    ("広告", "広告", NOUN, "コウコク", "コーコク", "", "", 0),
    word("会社", NOUN, "カイシャ", 0),
    ("今日", "今日", ADVERBIAL, "キョウ", "キョー", "", "", 0),
    ("勉強", "勉強", SAHEN, "ベンキョウ", "ベンキョー", "", "", 0),
    word("不足", SAHEN, "フソク", 0),
    ("相当", "相当", NOUN, "ソウトウ", "ソートー", "", "", 0),
    word("さん", "名詞,接尾,人名,*", "サン", 0),
    // 成句
    word("罰", NOUN, "バツ", 0),
    word("端", NOUN, "ハシ", 0),
    word("実", NOUN, "ミ", 0),
    word("品", NOUN, "シナ", 0),
    word("命", NOUN, "イノチ", 0),
    word("対", "名詞,接続詞的,*,*", "タイ", 0),
    word("角", NOUN, "カク", 0),
    word("我", NOUN, "ワレ", 0),
    word("体", NOUN, "カラダ", 0),
    word("目", NOUN, "メ", 0),
    word("場", NOUN, "バ", 0),
    ("口実", "口実", NOUN, "コウジツ", "コージツ", "", "", 0),
    word("利益", NOUN, "リエキ", 0),
    word("よく", "副詞,一般,*,*", "ヨク", 0),
    // 用言
    ("し", "する", VERB, "シ", "シ", "サ変・スル", "連用形", 0),
    (
        "起こり",
        "起こる",
        VERB,
        "オコリ",
        "オコリ",
        "五段・ラ行",
        "連用形",
        0,
    ),
    base("する", VERB, "スル"),
    base("書く", VERB, "カク"),
    base("吹く", VERB, "フク"),
    base("立つ", VERB, "タツ"),
    base("まく", VERB, "マク"),
    base("続く", VERB, "ツヅク"),
    base("当たる", VERB, "アタル"),
    base("与える", VERB, "アタエル"),
    base("発する", VERB, "ハッスル"),
    base("言う", VERB, "イウ"),
    base("結ぶ", VERB, "ムスブ"),
    base("選ぶ", VERB, "エラブ"),
    base("落とす", VERB, "オトス"),
    base("なす", VERB, "ナス"),
    base("測る", VERB, "ハカル"),
    base("通す", VERB, "トオス"),
    base("忘れる", VERB, "ワスレル"),
    base("洗う", VERB, "アラウ"),
    base("留まる", VERB, "トドマル"),
    base("おく", AUXILIARY_VERB, "オク"),
    base("いる", AUXILIARY_VERB, "イル"),
    base("得る", AUXILIARY_VERB, "エル"),
    base("強い", ADJECTIVE, "ツヨイ"),
    base("悪い", ADJECTIVE, "ワルイ"),
    base("いい", ADJECTIVE, "イイ"),
];

fn analyzer() -> Analyzer {
    let mut builder = DictBuilder::new();
    for &(surface, base_form, pos, reading, pronunciation, conj_type, conj_form, cost) in ROWS {
        builder.add_entry(DictEntry {
            surface: surface.into(),
            base_form: base_form.into(),
            pos: pos.into(),
            reading: reading.into(),
            pronunciation: pronunciation.into(),
            conj_type: conj_type.into(),
            conj_form: conj_form.into(),
            cost,
            ..Default::default()
        });
    }
    Analyzer::from_dict(builder.build().unwrap())
}

/// 語ごとの読みを `|` で区切って並べる（語の境界も一緒に確かめる）
fn readings(analyzer: &mut Analyzer, text: &str) -> String {
    analyzer
        .try_tokenize(text)
        .unwrap()
        .iter()
        .map(|token| token.reading.as_ref())
        .collect::<Vec<_>>()
        .join("|")
}

fn check(cases: &[(&str, &str)]) {
    let mut analyzer = analyzer();
    for &(text, expected) in cases {
        assert_eq!(readings(&mut analyzer, text), expected, "{text}");
    }
}

#[test]
fn interrogative_what_reads_nan_before_function_words_and_counters() {
    check(&[
        ("何の話", "ナン|ノ|ハナシ"),
        ("何でも", "ナン|デモ"),
        ("何という名前", "ナン|トイウ|ナマエ"),
        ("何が", "ナニ|ガ"),
        ("何を", "ナニ|ヲ"),
        // 位と助数詞は「三」と同じ音便
        ("何百人", "ナン|ビャク|ニン"),
        ("何千", "ナン|ゼン"),
        ("何本", "ナン|ボン"),
        // 1 語の「何分」は、時間を尋ねる並びだけナンプン
        ("何分も", "ナンプン|モ"),
        ("何分にも", "ナニブン|ニ|モ"),
    ]);
}

#[test]
fn function_nouns_follow_the_construction_they_appear_in() {
    check(&[
        ("こんな風に書く", "コンナ|フウ|ニ|カク"),
        ("こんな風に吹く", "コンナ|カゼ|ニ|フク"),
        ("強い風が吹く", "ツヨイ|カゼ|ガ|フク"),
        ("二人の間に立つ", "フタリ|ノ|アイダ|ニ|タツ"),
        ("間が悪い", "マ|ガ|ワルイ"),
        ("この節では", "コノ|セツ|デ|ハ"),
        ("竹の節", "タケ|ノ|フシ"),
        ("ある種の問題", "アル|シュ|ノ|モンダイ"),
        ("種をまく", "タネ|ヲ|マク"),
        ("一番上", "イチバン|ウエ"),
        ("理論上", "リロン|ジョウ"),
        ("三歳下", "サン|サイ|シタ"),
        ("兄弟共に", "キョウダイ|トモ|ニ"),
        ("私共に", "ワタクシ|ドモ|ニ"),
        ("相反する", "アイハン|スル"),
        ("相反の", "ソウハン|ノ"),
        ("満を持して", "マン|ヲ|ジ|シ|テ"),
        ("放っておく", "ホウッ|テ|オク"),
        ("光を放っている", "ヒカリ|ヲ|ハナッ|テ|イル"),
    ]);
}

#[test]
fn phrase_initial_ato_separates_later_time_order_and_the_sino_prefix() {
    check(&[
        ("後に判明する", "ノチニ|ハンメイ|スル"),
        ("後に続く", "アト|ニ|ツヅク"),
        ("後には続く", "アト|ニ|ハ|ツヅク"),
        ("後の家康", "ノチ|ノ|イエヤス"),
        ("後の問題", "アト|ノ|モンダイ"),
        ("後年度", "コウ|ネンド"),
        // 数量からの隔たり
        ("三人も後に", "サン|ニン|モ|アト|ニ"),
    ]);
}

#[test]
fn ample_twelve_tenths_is_not_twelve_minutes() {
    check(&[
        ("十二分に", "ジュウニブン|ニ"),
        ("三時十二分に", "サン|ジ|ジュウ|ニ|フン|ニ"),
    ]);
}

#[test]
fn compound_heads_take_their_voiced_readings() {
    check(&[
        ("広告会社", "コウコク|ガイシャ"),
        ("今日会社に", "キョウ|カイシャ|ニ"),
        ("会社に", "カイシャ|ニ"),
        ("勉強不足", "ベンキョウ|ブソク"),
        ("相当不足する", "ソウトウ|フソク|スル"),
        ("三人不足", "サン|ニン|フソク"),
    ]);
}

#[test]
fn placeholder_circles_are_read_maru() {
    check(&[
        ("〇〇さん", "マルマル|サン"),
        ("〇〇の話", "マルマル|ノ|ハナシ"),
        ("〇〇円", "マルマル|エン"),
        // 2 桁の数字
        ("〇〇年代", "レイ|レイ|ネンダイ"),
        ("三〇〇人", "サンビャク|ニン"),
    ]);
}

#[test]
fn fixed_phrases_select_their_idiomatic_readings() {
    check(&[
        ("罰が当たる", "バチ|ガ|アタル"),
        ("罰を与える", "バツ|ヲ|アタエル"),
        ("端を発する", "タン|ヲ|ハッスル"),
        ("端に立つ", "ハシ|ニ|タツ"),
        ("実を言う", "ジツ|ヲ|イウ"),
        ("実を結ぶ", "ミ|ヲ|ムスブ"),
        ("品よく", "ヒン|ヨク"),
        ("品を選ぶ", "シナ|ヲ|エラブ"),
        ("命により", "メイ|ニヨリ"),
        ("命を落とす", "イノチ|ヲ|オトス"),
        ("対をなす", "ツイ|ヲ|ナス"),
        ("角が立つ", "カド|ガ|タツ"),
        ("角を測る", "カク|ヲ|ハカル"),
        ("我を通す", "ガ|ヲ|トオス"),
        ("私の我", "ワタクシ|ノ|ガ"),
        ("我を忘れる", "ワレ|ヲ|ワスレル"),
        ("体のいい口実", "テイ|ノ|イイ|コウジツ"),
        ("体を洗う", "カラダ|ヲ|アラウ"),
        ("目に留まる", "メ|ニ|トマル"),
        ("場に留まる", "バ|ニ|トドマル"),
    ]);
}

#[test]
fn auxiliary_uru_follows_a_continuative_verb() {
    check(&[
        ("起こり得る", "オコリ|ウル"),
        ("利益を得る", "リエキ|ヲ|エル"),
    ]);
}

#[test]
fn scaled_kanji_numerals_are_read_as_one_number() {
    check(&[
        ("五〇〇〇万ドル", "ゴセンマン|ドル"),
        ("一億五〇〇〇万円", "イチオクゴセンマン|エン"),
        ("一万五〇〇〇ドル", "イチマンゴセン|ドル"),
        ("一〇〇〇万を", "センマン|ヲ"),
        // 位付きの数は元の読みのまま
        ("一億二千万円", "イチ|オク|ニ|セン|マン|エン"),
        ("一〇万二千円", "イチ|レイ|マン|ニ|セン|エン"),
        // 世紀は 2 字でも概数にならない
        ("一九世紀", "ジュウキュウ|セイキ"),
        ("二一世紀", "ニジュウイッ|セイキ"),
    ]);
}

#[test]
fn added_counters_take_the_sound_change_of_their_numeral() {
    check(&[
        ("一世紀", "イッ|セイキ"),
        ("一社", "イッ|シャ"),
        ("十周年", "ジュッ|シュウネン"),
        ("一球", "イッ|キュウ"),
        ("一辺", "イッ|ペン"),
        ("一戸", "イッ|コ"),
        ("一項", "イッ|コウ"),
        ("一国", "イッ|コク"),
        ("三社", "サン|シャ"),
    ]);
}
