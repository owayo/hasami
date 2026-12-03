//! 確認済みの語彙の読みと、活用語・助詞の境界を配布辞書で保つ。
use hasami::Analyzer;

#[test]
#[ignore = "配布辞書が必要"]
fn distributed_common_noun_forms_in_context() {
    let dir = std::env::var("HASAMI_TEST_DICT_DIR")
        .unwrap_or_else(|_| format!("{}/dict", env!("CARGO_MANIFEST_DIR")));
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = Analyzer::load(format!("{dir}/{name}.hsd")).unwrap();
        for (surface, suffix, pos, reading, pronunciation) in [
            ("右打ち", "で挑む", "一般", "ミギウチ", "ミギウチ"),
            ("左打ち", "を試す", "一般", "ヒダリウチ", "ヒダリウチ"),
            (
                "胴上げ投手",
                "に選ばれた",
                "一般",
                "ドウアゲトウシュ",
                "ドーアゲトーシュ",
            ),
            (
                "囲み取材",
                "を受けた",
                "サ変接続",
                "カコミシュザイ",
                "カコミシュザイ",
            ),
            (
                "期待外れ",
                "な結果だ",
                "形容動詞語幹",
                "キタイハズレ",
                "キタイハズレ",
            ),
            (
                "期待はずれ",
                "な結果だ",
                "形容動詞語幹",
                "キタイハズレ",
                "キタイハズレ",
            ),
            ("リブランド", "する", "サ変接続", "リブランド", "リブランド"),
        ] {
            let text = format!("{surface}{suffix}");
            let tokens = analyzer.try_tokenize(&text).unwrap();
            let token = &tokens[0];
            assert!(token.is_known, "{name}: {text}");
            assert_eq!(&*token.surface, surface, "{name}: {text}");
            assert_eq!(&*token.pos, format!("名詞,{pos},*,*"), "{name}: {text}");
            assert_eq!(&*token.reading, reading, "{name}: {text}");
            assert_eq!(&*token.pronunciation, pronunciation, "{name}: {text}");
            assert_eq!(tokens[1].start, surface.len(), "{name}: {text}");
        }
    }
}

#[test]
#[ignore = "配布辞書が必要"]
fn distributed_reviewed_lexical_readings() {
    let dir = std::env::var("HASAMI_TEST_DICT_DIR")
        .unwrap_or_else(|_| format!("{}/dict", env!("CARGO_MANIFEST_DIR")));
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = Analyzer::load(format!("{dir}/{name}.hsd")).unwrap();
        for (text, expected) in [
            ("記事名", "キジメイ"),
            ("再現度", "サイゲンド"),
            ("進行方向", "シンコウホウコウ"),
            ("非人道的", "ヒジンドウテキ"),
            ("強酸性", "キョウサンセイ"),
            ("燃料電池自動車", "ネンリョウデンチジドウシャ"),
            ("大航海時代", "ダイコウカイジダイ"),
            ("狂牛病", "キョウギュウビョウ"),
            ("臭化銀", "シュウカギン"),
            ("二次面接", "ニジメンセツ"),
            ("伝道師", "デンドウシ"),
            ("行方不明者", "ユクエフメイシャ"),
            ("江風", "カワカゼ"),
            ("備中高松城", "ビッチュウタカマツジョウ"),
            (
                "SDガンダム GGENERATION",
                "エスディーガンダムジージェネレーション",
            ),
            ("光電流", "コウデンリュウ"),
            ("Grand Prix", "グランプリ"),
            ("日経MJ", "ニッケイエムジェイ"),
            ("Wi-Fi", "ワイファイ"),
            ("細川忠興", "ホソカワタダオキ"),
            ("土方歳三", "ヒジカタトシゾウ"),
        ] {
            if text == "Grand Prix" && name == "ipadic-neologd" {
                continue;
            }
            let tokens = analyzer.try_tokenize(text).unwrap();
            let reading: String = tokens.iter().map(|token| &*token.reading).collect();
            assert_eq!(reading, expected, "{name}: {text}: {tokens:?}");
        }
        for (text, rejected) in [
            ("国ごとに比べる。", "国ご"),
            ("服も洗う。", "服も"),
            ("家で休む。", "家で"),
            ("困らないよう水を用意する。", "よう水"),
            ("昨日模写した絵を見せる。", "した絵"),
            ("海のない国を訪ねる。", "ない国"),
            ("初回のみ予約できる。", "回のみ"),
            ("太郎は兵を集めた。", "は兵"),
            ("弱い者いじめを許さない。", "い者"),
            ("検査した回数を数える。", "した回"),
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            assert!(
                !tokens.iter().any(|token| &*token.surface == rejected),
                "{name}: {text}: {tokens:?}"
            );
        }
        for text in [
            "用水",
            "揚水",
            "下絵",
            "内国",
            "家出",
            "服喪",
            "回し飲み",
            "医者",
            "歯医者",
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            assert_eq!(tokens.len(), 1, "{name}: {text}: {tokens:?}");
            assert!(tokens[0].is_known, "{name}: {text}");
        }
    }
}

#[test]
#[ignore = "配布辞書が必要"]
fn distributed_reviewed_pronunciations_and_missing_reading_tails() {
    let dir = std::env::var("HASAMI_TEST_DICT_DIR")
        .unwrap_or_else(|_| format!("{}/dict", env!("CARGO_MANIFEST_DIR")));
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = Analyzer::load(format!("{dir}/{name}.hsd")).unwrap();
        for (text, expected) in [
            ("入れ子構造", "イレココーゾー"),
            ("君の名は。", "キミノナワ"),
            ("386BSD", "サンハチロクビーエスディー"),
            ("4.4BSD-Lite", "ヨンテンヨンビーエスディーライト"),
            ("愛聴", "アイチョー"),
            ("ラジオ第1放送", "ラジオダイイチホーソー"),
            ("ニコニコ生放送", "ニコニコナマホーソー"),
            ("大喜利", "オーギリ"),
            ("表計算ソフト", "ヒョーケイサンソフト"),
            ("採卵鶏", "サイランケイ"),
            (
                "チャーリーとチョコレート工場",
                "チャーリートチョコレートコージョー",
            ),
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            let pronunciation: String = tokens.iter().map(|token| &*token.pronunciation).collect();
            assert_eq!(pronunciation, expected, "{name}: {text}: {tokens:?}");
        }
        for (text, ending) in [
            ("ベンジャミン・バトン 数奇な人生", "ジンセイ"),
            ("滋賀県立彦根東高等学校", "ガッコウ"),
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            let reading: String = tokens.iter().map(|token| &*token.reading).collect();
            assert!(reading.ends_with(ending), "{name}: {text}: {tokens:?}");
        }
    }
}

#[test]
#[ignore = "配布辞書が必要"]
fn distributed_common_dormitory_closure_reading_and_boundaries() {
    let dir = std::env::var("HASAMI_TEST_DICT_DIR")
        .unwrap_or_else(|_| format!("{}/dict", env!("CARGO_MANIFEST_DIR")));
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = Analyzer::load(format!("{dir}/{name}.hsd")).unwrap();
        for (text, following, following_pos) in [
            ("学生寮は来月閉寮する。", "する", "動詞,自立,*,*"),
            ("閉寮の予定を知らせる。", "の", "助詞,連体化,*,*"),
            ("閉寮を延期する。", "を", "助詞,格助詞,一般,*"),
            ("今月は閉寮しない。", "し", "動詞,自立,*,*"),
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            let index = tokens
                .iter()
                .position(|token| &*token.surface == "閉寮")
                .unwrap_or_else(|| panic!("{name}: {text}: {tokens:?}"));
            let noun = &tokens[index];
            assert!(noun.is_known, "{name}: {text}: {tokens:?}");
            assert_eq!(&*noun.reading, "ヘイリョウ", "{name}: {text}");
            assert_eq!(&*noun.pronunciation, "ヘイリョー", "{name}: {text}");
            assert_eq!(&*noun.pos, "名詞,サ変接続,*,*", "{name}: {text}");
            assert_eq!(&*noun.base_form, "閉寮", "{name}: {text}");
            assert!(noun.conj_type.is_empty(), "{name}: {text}");
            assert!(noun.conj_form.is_empty(), "{name}: {text}");
            assert_eq!(Some(noun.start), text.find("閉寮"), "{name}: {text}");
            assert_eq!(noun.end - noun.start, "閉寮".len(), "{name}: {text}");
            let next = &tokens[index + 1];
            assert_eq!(&*next.surface, following, "{name}: {text}: {tokens:?}");
            assert_eq!(&*next.pos, following_pos, "{name}: {text}: {tokens:?}");
            assert_eq!(noun.end, next.start, "{name}: {text}: {tokens:?}");
            if following == "し" {
                assert_eq!(&*next.base_form, "する", "{name}: {text}");
                assert_eq!(&*tokens[index + 2].surface, "ない", "{name}: {text}");
                assert!(tokens[index + 2].is_negation(), "{name}: {text}");
            }
        }
        for (text, reading, pronunciation, pos) in [
            ("閉校", "ヘイコウ", "ヘイコー", "名詞,サ変接続,*,*"),
            ("閉館", "ヘイカン", "ヘイカン", "名詞,サ変接続,*,*"),
            ("入寮", "ニュウリョウ", "ニューリョー", "名詞,サ変接続,*,*"),
            ("寮", "リョウ", "リョー", "名詞,一般,*,*"),
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            assert_eq!(tokens.len(), 1, "{name}: {text}: {tokens:?}");
            let token = &tokens[0];
            assert!(token.is_known, "{name}: {text}");
            assert_eq!(&*token.surface, text, "{name}: {text}");
            assert_eq!(&*token.reading, reading, "{name}: {text}");
            assert_eq!(&*token.pronunciation, pronunciation, "{name}: {text}");
            assert_eq!(&*token.pos, pos, "{name}: {text}");
        }
    }
}

#[test]
#[ignore = "配布辞書が必要"]
fn distributed_baidu_company_temperature_and_surname() {
    let dir = std::env::var("HASAMI_TEST_DICT_DIR")
        .unwrap_or_else(|_| format!("{}/dict", env!("CARGO_MANIFEST_DIR")));
    let mut analyzer = Analyzer::load(format!("{dir}/ipadic-neologd-sudachi.hsd")).unwrap();
    for text in [
        "検索会社の百度（バイドゥ）が発表した。",
        "「百度(バイドゥ)」のサービスを利用した。",
        "検索サイト,百度,バイドゥ,で調べた。",
        "百度で検索する。",
    ] {
        let tokens = analyzer.try_tokenize(text).unwrap();
        let company = tokens
            .iter()
            .find(|t| t.surface.as_ref() == "百度")
            .unwrap();
        assert!(company.is_known, "{text}");
        assert_eq!(company.pos.as_ref(), "名詞,固有名詞,組織,*", "{text}");
        assert_eq!(company.reading.as_ref(), "バイドゥ", "{text}");
        assert_eq!(company.pronunciation.as_ref(), "バイドゥ", "{text}");
        assert_eq!(&text[company.start..company.end], "百度", "{text}");
    }
    for text in ["湯温は百度だ。", "水温は百度に達した。"] {
        let tokens = analyzer.try_tokenize(text).unwrap();
        let pair = tokens
            .windows(2)
            .find(|p| p[0].surface.as_ref() == "百")
            .unwrap();
        for (word, (surface, pos, reading)) in pair.iter().zip([
            ("百", "名詞,数,*,*", "ヒャク"),
            ("度", "名詞,接尾,助数詞,*", "ド"),
        ]) {
            assert_eq!(word.pos.as_ref(), pos, "{text}");
            assert_eq!(word.reading.as_ref(), reading, "{text}");
            assert_eq!(word.pronunciation.as_ref(), reading, "{text}");
            assert_eq!(&text[word.start..word.end], surface, "{text}");
        }
        assert_eq!(pair[0].end, pair[1].start);
    }
    for text in [
        "百度さんが来た。",
        "気温は百度さんが記録した。",
        "百度（ヒャクド）さん",
        "百度 (バイドゥ)を利用する。",
        "百度,バイドゥ,を並べた。",
    ] {
        let tokens = analyzer.try_tokenize(text).unwrap();
        let name = tokens
            .iter()
            .find(|t| t.surface.as_ref() == "百度")
            .unwrap();
        assert_eq!(name.pos.as_ref(), "名詞,固有名詞,人名,姓", "{text}");
        assert_eq!(name.reading.as_ref(), "ヒャクド", "{text}");
    }
    let tokens = analyzer.try_tokenize("百度参り").unwrap();
    assert_eq!(tokens[0].surface.as_ref(), "百度参り");
    assert_eq!(tokens[0].reading.as_ref(), "ヒャクドマイリ");
}

#[test]
#[ignore = "配布辞書が必要"]
fn distributed_song_title_and_particle_de() {
    let dir = std::env::var("HASAMI_TEST_DICT_DIR")
        .unwrap_or_else(|_| format!("{}/dict", env!("CARGO_MANIFEST_DIR")));
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = Analyzer::load(format!("{dir}/{name}.hsd")).unwrap();
        for text in ["椅子はそのままでよい。", "荷物はそのままで出発した。"]
        {
            let tokens = analyzer.try_tokenize(text).unwrap();
            let start = text.find("そのままで").unwrap();
            let end = start + "そのままで".len();
            let target: Vec<_> = tokens
                .iter()
                .filter(|t| start <= t.start && t.end <= end)
                .collect();
            assert!(target.len() >= 2, "{name}: {text}");
            let last = target.last().unwrap();
            assert_eq!(&*last.surface, "で", "{name}: {text}");
            assert!(
                last.pos.starts_with("助詞,") || last.pos.starts_with("助動詞,"),
                "{name}: {text}: {last:?}"
            );
            assert_eq!(last.end, end);
            let pronunciation: String = target.iter().map(|t| t.pronunciation.as_ref()).collect();
            assert_eq!(pronunciation, "ソノママデ");
        }
        for text in ["新曲『そのままで』を聞いた。", "曲名は「そのままで」です。"]
        {
            let tokens = analyzer.try_tokenize(text).unwrap();
            let title = tokens
                .iter()
                .find(|t| t.surface.as_ref() == "そのままで")
                .unwrap();
            assert!(title.is_known);
            assert_eq!(&*title.pos, "名詞,固有名詞,一般,*");
            assert_eq!(&*title.reading, "ソノママデ");
            assert_eq!(&text[title.start..title.end], "そのままで");
        }
    }
}

#[test]
#[ignore = "配布辞書が必要"]
fn distributed_sensory_terms_have_common_noun_readings() {
    let dir = std::env::var("HASAMI_TEST_DICT_DIR")
        .unwrap_or_else(|_| format!("{}/dict", env!("CARGO_MANIFEST_DIR")));
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = Analyzer::load(format!("{dir}/{name}.hsd")).unwrap();
        for (surface, reading, pronunciation) in [
            ("平衡覚", "ヘイコウカク", "ヘイコーカク"),
            ("平衡砂", "ヘイコウサ", "ヘイコーサ"),
            ("聴細胞", "チョウサイボウ", "チョーサイボー"),
            ("色素胞", "シキソホウ", "シキソホー"),
            ("視紅", "シコウ", "シコー"),
            ("舌乳頭", "ゼツニュウトウ", "ゼツニュートー"),
            ("原皮質", "ゲンヒシツ", "ゲンヒシツ"),
        ] {
            for text in [surface.to_string(), format!("{surface}を調べる。")] {
                let tokens = analyzer.try_tokenize(&text).unwrap();
                let token = &tokens[0];
                assert!(token.is_known, "{name}: {text}");
                assert_eq!(&*token.surface, surface, "{name}: {text}");
                assert_eq!(&*token.pos, "名詞,一般,*,*", "{name}: {text}");
                assert_eq!(&*token.reading, reading, "{name}: {text}");
                assert_eq!(&*token.pronunciation, pronunciation, "{name}: {text}");
                assert_eq!(&text[token.start..token.end], surface, "{name}: {text}");
            }
        }
    }
}

#[test]
#[ignore = "配布辞書が必要"]
fn distributed_common_nouns_follow_their_immediate_context() {
    let dir = std::env::var("HASAMI_TEST_DICT_DIR")
        .unwrap_or_else(|_| format!("{}/dict", env!("CARGO_MANIFEST_DIR")));
    let mut analyzer = Analyzer::load(format!("{dir}/ipadic-neologd-sudachi.hsd")).unwrap();
    for (text, target, reading, pronunciation) in [
        ("封筒の中身は何ですか。", "何", "ナン", "ナン"),
        ("一番下の印は何でしょう。", "何", "ナン", "ナン"),
        ("原因は何だったのか。", "何", "ナン", "ナン"),
        ("棚で何を見た。", "何", "ナニ", "ナニ"),
        ("何 ですか。", "何", "ナニ", "ナニ"),
        ("台車を運んでいる間に雨が降った。", "間", "アイダ", "アイダ"),
        ("生徒の間で広まった。", "間", "アイダ", "アイダ"),
        ("「音楽界隈」の間で広がる。", "間", "アイダ", "アイダ"),
        ("少し間を置こう。", "間", "マ", "マ"),
        ("今話題の絵本を開く。", "今", "イマ", "イマ"),
        ("設問 12 次の例を読む。", "次", "ツギ", "ツギ"),
        ("問題 5 次のAとBを入れ替える。", "次", "ツギ", "ツギ"),
        ("二次の方程式を解く。", "次", "ジ", "ジ"),
        ("社員の頭数を確かめた。", "頭数", "アタマカズ", "アタマカズ"),
        ("乗客の頭数を調べた。", "頭数", "アタマカズ", "アタマカズ"),
        ("牛の頭数を数える。", "頭数", "トウスウ", "トースー"),
        ("人の 頭数を数える。", "頭数", "トウスウ", "トースー"),
        ("説明に一言付け加える。", "一言", "ヒトコト", "ヒトコト"),
        ("一言する。", "一言", "イチゲン", "イチゲン"),
        ("一言居士だ。", "一言居士", "イチゲンコジ", "イチゲンコジ"),
        ("説明に一言 付け加える。", "一言", "イチゲン", "イチゲン"),
        ("観客が大勢いる。", "大勢", "オオゼイ", "オーゼイ"),
        ("大勢の学生が見学した。", "大勢", "オオゼイ", "オーゼイ"),
        ("大勢の人たちが歩いた。", "大勢", "オオゼイ", "オーゼイ"),
        ("大勢の人達が集った。", "大勢", "オオゼイ", "オーゼイ"),
        ("大勢の顧客に会う。", "大勢", "オオゼイ", "オーゼイ"),
        ("大勢の前で歌う。", "大勢", "オオゼイ", "オーゼイ"),
        ("目上・目下・同僚を区別する。", "目下", "メシタ", "メシタ"),
        ("目下の人から目上へ渡す。", "目下", "メシタ", "メシタ"),
        ("目上,目下,同僚を区別する。", "目下", "メシタ", "メシタ"),
        ("目下の課題に取り組む。", "目下", "モッカ", "モッカ"),
        ("資源ごみの分別に従う。", "分別", "ブンベツ", "ブンベツ"),
        (
            "台座の上方移動を止める。",
            "上方",
            "ジョウホウ",
            "ジョーホー",
        ),
        ("上方の文化を伝える。", "上方", "カミガタ", "カミガタ"),
        ("上方 移動", "上方", "カミガタ", "カミガタ"),
        ("一見客を迎える。", "一見", "イチゲン", "イチゲン"),
        ("一見のお客が来た。", "一見", "イチゲン", "イチゲン"),
        ("一見すると簡単だ。", "一見", "イッケン", "イッケン"),
        ("相手には下手に出よう。", "下手", "シタテ", "シタテ"),
        ("下手に触ると危ない。", "下手", "ヘタ", "ヘタ"),
        ("役者は舞台の下手に出る。", "下手", "シモテ", "シモテ"),
        ("舞台では上手から下手に出る。", "下手", "シモテ", "シモテ"),
        ("舞台の下手から登場した。", "下手", "シモテ", "シモテ"),
        ("舞台では相手に下手に出る。", "下手", "シタテ", "シタテ"),
        ("舞台の下手に 出る。", "下手", "ヘタ", "ヘタ"),
        ("「舞台の下手に出る」と書いた。", "下手", "ヘタ", "ヘタ"),
        (
            "この記号には二重の意味がある。",
            "二重",
            "ニジュウ",
            "ニジュー",
        ),
        ("二重関心モデルを検討する。", "二重", "ニジュウ", "ニジュー"),
        ("二重まぶたを描く。", "二重", "フタエ", "フタエ"),
        ("空き缶を分別する。", "分別", "ブンベツ", "ブンベツ"),
        ("分別のある人だ。", "分別", "フンベツ", "フンベツ"),
        ("紙の 分別を始める。", "分別", "フンベツ", "フンベツ"),
        ("大勢で集まった。", "大勢", "オオゼイ", "オーゼイ"),
        ("賛成が大勢を占めた。", "大勢", "タイセイ", "タイセイ"),
        ("歴史学の大家が登壇した。", "大家", "タイカ", "タイカ"),
        ("版画の大家を招いた。", "大家", "タイカ", "タイカ"),
        ("隣の大家に尋ねる。", "大家", "オオヤ", "オーヤ"),
        ("心中は穏やかだった。", "心中", "シンチュウ", "シンチュー"),
        ("心中を察する。", "心中", "シンチュウ", "シンチュー"),
        ("二人で心中する。", "心中", "シンジュウ", "シンジュー"),
        ("一月ほど待った。", "一月", "ヒトツキ", "ヒトツキ"),
        ("一月前に注文した。", "一月", "ヒトツキ", "ヒトツキ"),
        ("一月号を買った。", "一月", "イチガツ", "イチガツ"),
        ("一月ほど寒い月はない。", "一月", "イチガツ", "イチガツ"),
        ("一月前半に調査した。", "一月", "イチガツ", "イチガツ"),
        ("大勢 の学生が見学した。", "大勢", "タイセイ", "タイセイ"),
        (
            "私は、何人もの見学者を案内した。",
            "何人",
            "ナンニン",
            "ナンニン",
        ),
        ("次々と何人も入口に並んだ。", "何人", "ナンニン", "ナンニン"),
    ] {
        let tokens = analyzer.try_tokenize(text).unwrap();
        let start = text.find(target).unwrap();
        let end = start + target.len();
        let span: Vec<_> = tokens
            .iter()
            .filter(|t| start <= t.start && t.end <= end)
            .collect();
        let surface: String = span.iter().map(|t| t.surface.as_ref()).collect();
        let actual_reading: String = span.iter().map(|t| t.reading.as_ref()).collect();
        let actual_pronunciation: String = span.iter().map(|t| t.pronunciation.as_ref()).collect();
        assert!(span.iter().all(|token| token.is_known), "{text}");
        assert_eq!(surface, target, "{text}");
        assert_eq!(actual_reading, reading, "{text}");
        assert_eq!(actual_pronunciation, pronunciation, "{text}");
    }
}
