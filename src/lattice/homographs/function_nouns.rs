//! 連体修飾や位置・範囲を表す構文で、機能的に使う名詞の読みを選び直す。
//!
//! どの語も、単独では別の読み（風=カゼ、間=マ、節=フシ、種=タネ、接尾辞の上=ジョウ・下=カ・共=ドモ）が
//! 正しい文脈を持つ。ここでは隣の語の表層形・品詞・活用形で用法が決まる並びだけを扱い、
//! 反例（強い風が吹く、間が悪い、竹の節、種をまく、理論上は、私共に）はそのままにする。

use super::{
    CASE_PARTICLE, COUNTER, Candidate, Correction, GENITIVE, NOUN, NUMBER, SAHEN, Token, VERB,
    fixed, verb,
};

const ADNOMINAL: &str = "連体詞,*,*,*";
const BINDING_PARTICLE: &str = "助詞,係助詞,*,*";
const COMMA: &str = "記号,読点,*,*";
const SUFFIX: &str = "名詞,接尾,一般,*";
const ADVERBIAL_SUFFIX: &str = "名詞,接尾,副詞可能,*";
const ADVERBIAL_NOUN: &str = "名詞,副詞可能,*,*";

const MANNER: &[Candidate] = &[("風", "風", SUFFIX, "フウ")];
const INTERVAL: &[Candidate] = &[("間", "間", ADVERBIAL_NOUN, "アイダ")];
const SECTION: &[Candidate] = &[("節", "節", NOUN, "セツ")];
const KIND: &[Candidate] = &[("種", "種", NOUN, "シュ")];
const ABOVE: &[Candidate] = &[("上", "上", NOUN, "ウエ")];
const BELOW: &[Candidate] = &[("下", "下", NOUN, "シタ")];
const TOGETHER: &[Candidate] = &[("共", "共", SUFFIX, "トモ")];
const CONFLICT: &[Candidate] = &[("相反", "相反", SAHEN, "アイハン")];
/// 「満を持して」の満。辞書に普通名詞が無ければ発音を補う（[`super::replacements`]）。
pub(super) const FULLNESS: Candidate = ("満", "満", NOUN, "マン");

fn is_noun(token: &Token, words: &[&str]) -> bool {
    token.is_known_base_form()
        && token.pos.starts_with("名詞,")
        && words.contains(&token.surface.as_ref())
}

fn adnominal(token: &Token, words: &[&str]) -> bool {
    fixed(token, words, ADNOMINAL)
}

fn comma(token: &Token) -> bool {
    fixed(token, &["、", ","], COMMA)
}

/// 断定の助動詞「だ」の連体形「な」
fn copula_na(token: &Token) -> bool {
    token.is_known
        && token.surface.as_ref() == "な"
        && token.base_form.as_ref() == "だ"
        && token.pos.as_ref() == "助動詞,*,*,*"
        && token.conj_form.as_ref() == "体言接続"
}

/// 「こんな風に」「どういう風な」のフウ。風（カゼ）を受ける述語が続くときは変えない。
fn manner(tokens: &[Token], i: usize) -> Option<Correction> {
    let previous = &tokens[i.checked_sub(1)?];
    let demonstrative = adnominal(
        previous,
        &[
            "こんな",
            "そんな",
            "あんな",
            "どんな",
            "こういう",
            "そういう",
            "ああいう",
            "どういう",
        ],
    ) || fixed(previous, &["という"], "助詞,格助詞,連語,*");
    if !demonstrative {
        return None;
    }
    match &tokens[i + 1..] {
        [na, ..] if copula_na(na) => Some((i - 1..i + 2, MANNER, 1)),
        // こういう風だった、そういう風です
        [copula, ..]
            if copula.is_known
                && copula.pos.as_ref() == "助動詞,*,*,*"
                && matches!(copula.base_form.as_ref(), "だ" | "です")
                && matches!(copula.conj_type.as_ref(), "特殊・ダ" | "特殊・デス") =>
        {
            Some((i - 1..i + 2, MANNER, 1))
        }
        [ni, rest @ ..]
            if fixed(ni, &["に"], CASE_PARTICLE) || fixed(ni, &["に"], "助詞,副詞化,*,*") =>
        {
            // 「こんな風に吹かれたら」「どんな風に乗るか」は気象の風
            let wind = rest.first().is_some_and(|next| {
                next.is_known
                    && matches!(
                        next.base_form.as_ref(),
                        "吹く"
                            | "吹かれる"
                            | "あおる"
                            | "煽る"
                            | "乗る"
                            | "なびく"
                            | "靡く"
                            | "揺れる"
                            | "当たる"
                            | "あたる"
                            | "さらす"
                            | "晒す"
                            | "飛ばす"
                            | "舞う"
                            | "逆らう"
                            | "向かう"
                            | "耐える"
                    )
            });
            (!wind).then_some((i - 1..i + 2, MANNER, 1))
        }
        _ => None,
    }
}

/// 「の」を挟んで間（ま）を修飾する語。部屋の名・芸の間合い・ごく短い時間の成句
const MA_MODIFIERS: &[&str] = &[
    "咄嗟",
    "とっさ",
    "僅",
    "僅か",
    "わずか",
    "束",
    "一瞬",
    "一拍",
    "寸",
    "茶",
    "床",
    "居",
    "客",
    "次",
    "仏",
    "板",
    "土",
    "奥",
    "控え",
    "応接",
    "謁見",
    "広",
    "松",
    "竹",
    "梅",
    "桜",
    "菊",
    "藤",
    "鶴",
    "亀",
    "鳳凰",
    "漫才",
    "落語",
    "芝居",
    "台詞",
    "セリフ",
    "演技",
    "演奏",
    "会話",
    "話",
    "呼吸",
    "絶妙",
    "独特",
    "微妙",
];

/// 間（ま）を主語・目的語にとる述語（間が悪い、間を置く、間が持たない）
fn timing_predicate(token: &Token) -> bool {
    token.is_known
        && matches!(
            token.base_form.as_ref(),
            "悪い"
                | "いい"
                | "良い"
                | "よい"
                | "絶妙"
                | "持つ"
                | "もつ"
                | "持てる"
                | "もてる"
                | "置く"
                | "おく"
                | "取る"
                | "とる"
                | "空く"
                | "あく"
                | "空ける"
                | "あける"
                | "抜ける"
                | "詰める"
                | "埋める"
                | "外す"
                | "計る"
                | "測る"
                | "はかる"
                | "読む"
                | "与える"
                | "ある"
                | "ない"
        )
}

/// 連体修飾の述語の末尾（基本形の動詞・補助動詞、過去の「た」「だ」）
fn adnominal_predicate(token: &Token) -> bool {
    if !token.is_known {
        return false;
    }
    if token.pos.starts_with("動詞,") {
        // 「あっと思う間に」「あっという間に」はマ
        return token.conj_form.as_ref() == "基本形"
            && !matches!(token.base_form.as_ref(), "思う" | "いう" | "言う");
    }
    token.pos.as_ref() == "助動詞,*,*,*"
        && token.conj_type.as_ref() == "特殊・タ"
        && token.conj_form.as_ref() == "基本形"
}

/// 範囲・期間・相互の関係を表す「間」（アイダ）
fn interval(tokens: &[Token], i: usize) -> Option<Correction> {
    let before = &tokens[..i];
    let after = &tokens[i + 1..];
    // 間を・間が + 間合いの述語はマ
    if let [particle, predicate, ..] = after
        && (fixed(particle, &["が", "を"], CASE_PARTICLE)
            || fixed(particle, &["は", "も"], BINDING_PARTICLE))
        && timing_predicate(predicate)
    {
        return None;
    }
    match before {
        // 二人の間、しばらくの間、会議の間
        [.., modifier, no]
            if fixed(no, &["の"], GENITIVE)
                && modifier.end == no.start
                && !MA_MODIFIERS.contains(&modifier.surface.as_ref()) =>
        {
            Some((i - 1..i + 1, INTERVAL, 1))
        }
        // 話している間は、待つ間に、戻ってくる間まで
        [.., predicate] if adnominal_predicate(predicate) => {
            let [next, ..] = after else {
                return None;
            };
            let tail = fixed(next, &["に", "まで"], CASE_PARTICLE)
                || fixed(next, &["は", "も"], BINDING_PARTICLE)
                || fixed(next, &["の"], GENITIVE)
                || fixed(next, &["だけ", "まで"], "助詞,副助詞,*,*")
                || comma(next);
            tail.then_some((i - 1..i + 2, INTERVAL, 1))
        }
        // 文や節の頭の「間に入る」「間に立つ」
        _ => {
            let [ni, action, ..] = after else {
                return None;
            };
            (fixed(ni, &["に"], CASE_PARTICLE)
                && verb(
                    action,
                    &["入る", "立つ", "置く", "挟む", "挟まる", "割り込む"],
                ))
            .then_some((i..i + 3, INTERVAL, 1))
        }
    }
}

/// 文書の区切りを指す「節」（セツ）と、折を表す「その節は」
fn section(tokens: &[Token], i: usize) -> Option<Correction> {
    let before = &tokens[..i];
    let after = &tokens[i + 1..];
    // 位置を表す語 + の + 節（前の節、次の節、以下の節）
    if let [.., position, no] = before
        && fixed(no, &["の"], GENITIVE)
        && is_noun(
            position,
            &[
                "前", "次", "後", "上", "下", "以下", "以上", "上記", "前述", "後述", "最初",
                "最後", "冒頭", "別", "他", "各",
            ],
        )
    {
        return Some((i - 2..i + 1, SECTION, 1));
    }
    let [.., determiner] = before else {
        return None;
    };
    if !adnominal(determiner, &["この", "その", "あの", "どの", "本", "各"])
        && !fixed(determiner, &["本", "各", "同"], "接頭詞,名詞接続,*,*")
    {
        return None;
    }
    // 「この節を歌う」「その節が気に入る」の旋律は外す
    let [next, ..] = after else {
        return None;
    };
    let structural = fixed(next, &["で", "に"], CASE_PARTICLE)
        || fixed(next, &["は", "も"], BINDING_PARTICLE)
        || fixed(next, &["の"], GENITIVE)
        || (next.is_known && next.surface.as_ref() == "で" && next.pos.as_ref() == "助動詞,*,*,*")
        || comma(next);
    structural.then_some((i - 1..i + 2, SECTION, 1))
}

/// 「ある種の」「この種の」の種類（シュ）。種子の話題が続くときは変えない。
fn kind(tokens: &[Token], i: usize) -> Option<Correction> {
    let determiner = &tokens[i.checked_sub(1)?];
    let [no, head, ..] = &tokens[i + 1..] else {
        return None;
    };
    if !fixed(no, &["の"], GENITIVE) {
        return None;
    }
    if adnominal(determiner, &["ある"]) {
        return Some((i - 1..i + 2, KIND, 1));
    }
    let seed = is_noun(
        head,
        &[
            "発芽",
            "芽",
            "殻",
            "皮",
            "中身",
            "油",
            "重さ",
            "大きさ",
            "色",
            "形",
            "数",
            "袋",
            "保存",
            "まき方",
            "蒔き方",
            "植え方",
            "表面",
            "中",
        ],
    );
    (adnominal(determiner, &["この", "その", "同じ"]) && !seed).then_some((i - 1..i + 2, KIND, 1))
}

/// 「一番上」「一つ下」「三歳上」のように、程度・順位・差を表す語に続く上下（ウエ・シタ）
fn above_or_below(tokens: &[Token], i: usize) -> Option<Correction> {
    let token = &tokens[i];
    let previous = &tokens[i.checked_sub(1)?];
    if previous.end != token.start || !previous.is_known_base_form() {
        return None;
    }
    let degree = matches!(
        previous.surface.as_ref(),
        "一番"
            | "いちばん"
            | "一つ"
            | "二つ"
            | "三つ"
            | "ひとつ"
            | "ふたつ"
            | "ワンランク"
            | "一段"
            | "一回り"
            | "ひと回り"
            | "少し"
            | "すぐ"
            | "はるか"
            | "遥か"
            | "ずっと"
            | "もっと"
    );
    // 数量の差（三歳上、一学年下、二段上）。「理論上」「事実上」のような名詞 + 上は変えない。
    let difference = previous.pos.as_ref() == "名詞,接尾,助数詞,*"
        && matches!(
            previous.surface.as_ref(),
            "歳" | "才"
                | "学年"
                | "年"
                | "階"
                | "段"
                | "ランク"
                | "レベル"
                | "期"
                | "代"
                | "世代"
                | "級"
                | "つ"
                | "個"
                | "回り"
                | "桁"
        )
        && i.checked_sub(2).is_some_and(|j| {
            tokens[j].end == previous.start && tokens[j].pos.as_ref() == "名詞,数,*,*"
        });
    if !degree && !difference {
        return None;
    }
    let specs = if token.surface.as_ref() == "上" {
        ABOVE
    } else {
        BELOW
    };
    Some((i - 1..i + 1, specs, 1))
}

/// 「兄弟共に」「両チーム共に」のトモ。へりくだる「私共」「手前共」と、複数の「者共」はドモ。
fn together(tokens: &[Token], i: usize) -> Option<Correction> {
    let previous = &tokens[i.checked_sub(1)?];
    let [ni, ..] = &tokens[i + 1..] else {
        return None;
    };
    (fixed(ni, &["に"], CASE_PARTICLE)
        && previous.end == tokens[i].start
        && previous.is_known
        && previous.pos.starts_with("名詞,")
        && !previous.pos.starts_with("名詞,代名詞,")
        && !matches!(
            previous.surface.as_ref(),
            "私" | "わたくし" | "わたし" | "手前" | "者" | "野郎" | "男" | "女" | "奴" | "餓鬼"
        ))
    .then_some((i - 1..i + 2, TOGETHER, 1))
}

/// 「相反する」「相反した」のアイハン。名詞の「利益相反」「相反の関係」はソウハンのまま。
fn conflict(tokens: &[Token], i: usize) -> Option<Correction> {
    let [suru, ..] = &tokens[i + 1..] else {
        return None;
    };
    (suru.is_known
        && suru.base_form.as_ref() == "する"
        && suru.pos.as_ref() == VERB
        && tokens[i].end == suru.start)
        .then_some((i..i + 2, CONFLICT, 1))
}

/// 「満を持して」「満を持す」
fn fullness(tokens: &[Token], i: usize) -> Option<Correction> {
    let [wo, hold, rest @ ..] = &tokens[i + 1..] else {
        return None;
    };
    if !fixed(wo, &["を"], CASE_PARTICLE) || !hold.is_known {
        return None;
    }
    let len = match (hold.surface.as_ref(), hold.base_form.as_ref(), rest) {
        // 持（サ変接続）+ し・す・する
        ("持", "持", [suru, ..])
            if hold.pos.as_ref() == SAHEN
                && suru.is_known
                && matches!(suru.base_form.as_ref(), "する" | "す") =>
        {
            4
        }
        ("持し" | "持す" | "持する" | "持さ", "持する" | "持す", _)
            if hold.pos.starts_with("動詞,") =>
        {
            3
        }
        _ => return None,
    };
    const SPECS: &[Candidate] = &[FULLNESS];
    Some((i..i + len, SPECS, 1))
}

/// 「後に」に続いて、順序・位置の後（アト）を受ける述語（後に続く、後に残る、その場を後にする）
fn follows_behind(token: &Token) -> bool {
    token.is_known
        && token.pos.starts_with("動詞,")
        && matches!(
            token.base_form.as_ref(),
            "続く"
                | "つづく"
                | "引く"
                | "引ける"
                | "残る"
                | "残す"
                | "する"
                | "なる"
                | "回す"
                | "まわす"
                | "控える"
                | "従う"
                | "付く"
                | "つく"
                | "置く"
                | "来る"
                | "くる"
                | "退く"
                | "下がる"
        )
}

/// 文節の頭の「後」（アト）のうち、時が下ってからを表す「後に」「後の（人名・年号）」（ノチ）と、
/// 漢語に直結する接頭辞（後年度・後工程のコウ）を選び直す。
///
/// 「〜の後」「〜した後」は非自立の名詞、「三年後」は接尾辞として解析されるので対象にならない。
pub(super) fn later(tokens: &[Token], i: usize) -> Option<Correction> {
    const LATER_ON: &[Candidate] = &[("後に", "後に", "副詞,一般,*,*", "ノチニ")];
    const AFTERWARDS: &[Candidate] = &[("後", "後", "名詞,非自立,副詞可能,*", "ノチ")];
    const REAR: &[Candidate] = &[("後", "後", "接頭詞,名詞接続,*,*", "コウ")];
    let token = &tokens[i];
    if !(token.is_known_base_form()
        && token.pos.as_ref() == ADVERBIAL_NOUN
        && token.reading.as_ref() == "アト")
    {
        return None;
    }
    // 文節の頭（文頭、句読点・括弧の後、助詞の後）。「少し後に」「すぐ後の」は順序のアト。
    // 「何年か後に」「一年以上も後に」は数量からの隔たりなので、これもアト
    let head = i.checked_sub(1).is_none_or(|p| {
        let previous = &tokens[p];
        if previous.pos.starts_with("記号,") {
            return true;
        }
        let measured = matches!(previous.surface.as_ref(), "か" | "も")
            && p.checked_sub(1).is_some_and(|q| {
                matches!(tokens[q].pos.as_ref(), NUMBER | COUNTER)
                    || matches!(
                        tokens[q].surface.as_ref(),
                        "以上" | "以下" | "余り" | "ほど" | "近く" | "程度"
                    )
            });
        previous.pos.starts_with("助詞,") && !measured
    });
    if !head {
        return None;
    }
    match &tokens[i + 1..] {
        [ni, rest @ ..] if fixed(ni, &["に"], CASE_PARTICLE) => {
            // 「後には何も残らない」「後には引かない」のように、係助詞を挟んでも順序のアト
            let rest = match rest {
                [topic, tail @ ..] if fixed(topic, &["は", "も"], BINDING_PARTICLE) => tail,
                _ => rest,
            };
            let behind = rest.first().is_some_and(follows_behind)
                || rest.iter().take(4).any(|token| {
                    token.is_known
                        && token.pos.starts_with("動詞,")
                        && matches!(
                            token.base_form.as_ref(),
                            "残る" | "残す" | "引く" | "引ける" | "続く" | "退く"
                        )
                });
            (!rest.is_empty() && !behind).then_some((i..i + 2, LATER_ON, 2))
        }
        [no, name, ..]
            if fixed(no, &["の"], GENITIVE)
                && name.is_known
                && name.pos.starts_with("名詞,固有名詞,") =>
        {
            Some((i..i + 2, AFTERWARDS, 1))
        }
        [noun, ..]
            if noun.is_known_base_form()
                && matches!(noun.pos.as_ref(), NOUN | SAHEN)
                && noun
                    .surface
                    .chars()
                    .all(|c| matches!(c, '\u{4e00}'..='\u{9fff}' | '々')) =>
        {
            Some((i..i + 2, REAR, 1))
        }
        _ => None,
    }
}

/// 「十二分に」のジュウニブン（十分を強めた語）。時刻・時間の「三時十二分に」「二十二分に」はフンのまま
pub(super) fn more_than_enough(tokens: &[Token], i: usize) -> Option<Correction> {
    const AMPLE: &[Candidate] = &[("十二分", "十二分", NOUN, "ジュウニブン")];
    let [ten, two, minutes, ni, ..] = &tokens[i..] else {
        return None;
    };
    if !(fixed(ten, &["十"], NUMBER)
        && fixed(two, &["二"], NUMBER)
        && fixed(minutes, &["分"], COUNTER)
        && minutes.reading.as_ref() == "フン"
        && fixed(ni, &["に"], CASE_PARTICLE))
    {
        return None;
    }
    let quantity = i.checked_sub(1).is_some_and(|p| {
        tokens[p].end == ten.start && matches!(tokens[p].pos.as_ref(), NUMBER | COUNTER)
    });
    (!quantity).then_some((i..i + 4, AMPLE, 3))
}

/// 「放っておく」「放ってはおけない」のホウッ（放る）。光・矢・言葉を「放つ」はそのまま
pub(super) fn leave_alone(tokens: &[Token], i: usize) -> Option<Correction> {
    const LEAVE: &[Candidate] = &[("放っ", "放る", VERB, "ホウッ")];
    let token = &tokens[i];
    if !(token.is_known
        && token.base_form.as_ref() == "放つ"
        && token.pos.as_ref() == VERB
        && token.conj_form.as_ref() == "連用タ接続"
        && token.reading.as_ref() == "ハナッ")
    {
        return None;
    }
    let te = |token: &Token| fixed(token, &["て"], "助詞,接続助詞,*,*");
    let keep = |token: &Token| {
        token.is_known
            && token.pos.starts_with("動詞,")
            && matches!(token.base_form.as_ref(), "おく" | "おける" | "置く")
    };
    match &tokens[i + 1..] {
        [particle, oku, ..] if te(particle) && keep(oku) => Some((i..i + 3, LEAVE, 1)),
        [particle, topic, oku, ..]
            if te(particle) && fixed(topic, &["は", "も"], BINDING_PARTICLE) && keep(oku) =>
        {
            Some((i..i + 4, LEAVE, 1))
        }
        _ => None,
    }
}

/// 対象の語と現在の読み・品詞から、規則を選ぶ
pub(super) fn correction(tokens: &[Token], i: usize) -> Option<Correction> {
    let token = &tokens[i];
    if !token.is_known_base_form() {
        return None;
    }
    match (
        token.surface.as_ref(),
        token.reading.as_ref(),
        token.pos.as_ref(),
    ) {
        ("風", "カゼ", NOUN) => manner(tokens, i),
        ("間", "マ", NOUN) => interval(tokens, i),
        ("節", "フシ", NOUN) => section(tokens, i),
        ("種", "タネ", NOUN) => kind(tokens, i),
        ("上", "ジョウ", ADVERBIAL_SUFFIX) | ("下", "カ", SUFFIX) => {
            above_or_below(tokens, i)
        }
        ("共", "ドモ", SUFFIX) => together(tokens, i),
        ("相反", "ソウハン", SAHEN) => conflict(tokens, i),
        ("満", _, pos) if pos.starts_with("名詞,固有名詞,人名,") => fullness(tokens, i),
        _ => None,
    }
}
