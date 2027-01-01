//! インテグレーションテスト: 辞書構築→解析→出力の一貫性検証
//! （辞書を組み立てるので `build` feature が要る）
#![cfg(feature = "build")]

use hasami::Dictionary;
use hasami::analyzer::{Analyzer, format_mecab, format_wakachi};
use hasami::dict::{DictBuilder, DictEntry};

#[test]
#[ignore = "配布辞書が必要"]
fn test_distributed_general_reading_repairs_preserve_grammar_and_names() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (word, reading, pronunciation) in [
            ("電動機", "デンドウキ", "デンドーキ"),
            ("ローター", "ローター", "ローター"),
            ("大隊長", "ダイタイチョウ", "ダイタイチョー"),
            ("中隊長", "チュウタイチョウ", "チュータイチョー"),
            ("役どころ", "ヤクドコロ", "ヤクドコロ"),
            ("鶏ささみ", "トリササミ", "トリササミ"),
            ("文字起こし", "モジオコシ", "モジオコシ"),
            ("即戦力", "ソクセンリョク", "ソクセンリョク"),
            ("議事録", "ギジロク", "ギジロク"),
            ("自社", "ジシャ", "ジシャ"),
            ("日焼け止め", "ヒヤケドメ", "ヒヤケドメ"),
            ("拡張機能", "カクチョウキノウ", "カクチョーキノー"),
            ("文字化け", "モジバケ", "モジバケ"),
            ("編集長", "ヘンシュウチョウ", "ヘンシューチョー"),
            ("目的語", "モクテキゴ", "モクテキゴ"),
            ("無添加", "ムテンカ", "ムテンカ"),
            ("国産車", "コクサンシャ", "コクサンシャ"),
            ("電子書籍", "デンシショセキ", "デンシショセキ"),
            ("古民家", "コミンカ", "コミンカ"),
            ("情報源", "ジョウホウゲン", "ジョーホーゲン"),
            ("マイページ", "マイページ", "マイページ"),
            ("個人情報", "コジンジョウホウ", "コジンジョーホー"),
            ("フォルダー", "フォルダー", "フォルダー"),
            (
                "インフォグラフィック",
                "インフォグラフィック",
                "インフォグラフィック",
            ),
            ("商品開発", "ショウヒンカイハツ", "ショーヒンカイハツ"),
            ("日常生活", "ニチジョウセイカツ", "ニチジョーセイカツ"),
            ("調査結果", "チョウサケッカ", "チョーサケッカ"),
            ("著作権侵害", "チョサクケンシンガイ", "チョサクケンシンガイ"),
            (
                "AIアシスタント",
                "エーアイアシスタント",
                "エーアイアシスタント",
            ),
        ] {
            for text in [word.to_owned(), format!("{word}の説明を確認する。")] {
                let tokens = analyzer.try_tokenize(&text).unwrap();
                let prefix = tokens
                    .iter()
                    .take_while(|token| token.end <= word.len())
                    .collect::<Vec<_>>();
                assert_eq!(prefix.last().map(|token| token.end), Some(word.len()));
                assert_eq!(
                    prefix
                        .iter()
                        .map(|t| t.reading.as_ref())
                        .collect::<String>(),
                    reading,
                    "{name}: {text}: {tokens:?}"
                );
                assert_eq!(
                    prefix
                        .iter()
                        .map(|t| t.pronunciation.as_ref())
                        .collect::<String>(),
                    pronunciation,
                    "{name}: {text}: {tokens:?}"
                );
                assert!(prefix.iter().all(|t| t.is_known));
                // 同音の人名もあるため、ローター単独では品詞を限定しない。
                if word != "ローター" || text != word {
                    assert!(
                        prefix.iter().all(|t| !t.pos.starts_with("名詞,固有名詞")),
                        "{name}: {text}: {tokens:?}"
                    );
                }
                for token in &tokens {
                    assert_eq!(&text[token.start..token.end], token.surface.as_ref());
                }
            }
        }
        let tokens = analyzer.tokenize("高さが低そうだ。");
        let index = tokens
            .iter()
            .position(|t| t.surface.as_ref() == "低")
            .unwrap();
        assert_eq!(tokens[index].base_form.as_ref(), "低い");
        assert_eq!(tokens[index].reading.as_ref(), "ヒク");
        assert!(tokens[index].pos.starts_with("形容詞,"));
        assert_eq!(tokens[index + 1].surface.as_ref(), "そう");
        let tokens = analyzer.tokenize("低層の建物。");
        assert_eq!(tokens[0].surface.as_ref(), "低層");
        assert_eq!(tokens[0].reading.as_ref(), "テイソウ");
        for text in ["三大方式を比較する。", "三大モデルを調べる。"] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens[0].surface.as_ref(), "三大", "{name}: {text}");
            assert_eq!(tokens[0].reading.as_ref(), "サンダイ", "{name}: {text}");
            assert!(tokens[0].pos.starts_with("名詞,一般"));
        }
        for text in ["三大さんに聞く。", "三大君が来る。"] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens[0].reading.as_ref(), "ミオウ", "{name}: {text}");
            assert!(tokens[0].pos.starts_with("名詞,固有名詞,人名,姓"));
        }
        let tokens = analyzer.tokenize("役所で手続きをする。");
        assert_eq!(tokens[0].reading.as_ref(), "ヤクショ");
        let tokens = analyzer.tokenize("御冥福をお祈りする旨を伝えた。");
        let particle = tokens.iter().find(|t| t.surface.as_ref() == "を").unwrap();
        assert!(particle.pos.starts_with("助詞,格助詞"));
        assert_eq!(particle.reading.as_ref(), "ヲ");
    }
}

#[test]
#[ignore = "配布辞書が必要"]
fn test_distributed_roles_and_academic_terms_keep_readings_and_common_pos() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (word, reading, pronunciation, pos) in [
            ("理事長", "リジチョウ", "リジチョー", "名詞,一般"),
            (
                "活動拠点",
                "カツドウキョテン",
                "カツドーキョテン",
                "名詞,一般",
            ),
            ("修正案", "シュウセイアン", "シューセイアン", "名詞,一般"),
            (
                "非常勤講師",
                "ヒジョウキンコウシ",
                "ヒジョーキンコーシ",
                "名詞,一般",
            ),
            (
                "教育機関",
                "キョウイクキカン",
                "キョーイクキカン",
                "名詞,一般",
            ),
            ("通信社", "ツウシンシャ", "ツーシンシャ", "名詞"),
            ("研究科", "ケンキュウカ", "ケンキューカ", "名詞"),
            ("課長補佐", "カチョウホサ", "カチョーホサ", "名詞,一般"),
            ("事務局", "ジムキョク", "ジムキョク", "名詞,一般"),
            ("社会科学", "シャカイカガク", "シャカイカガク", "名詞,一般"),
            ("応用科学", "オウヨウカガク", "オーヨーカガク", "名詞,一般"),
            ("公式戦", "コウシキセン", "コーシキセン", "名詞,一般"),
            ("土木工学", "ドボクコウガク", "ドボクコーガク", "名詞,一般"),
            ("英文学", "エイブンガク", "エイブンガク", "名詞,一般"),
            ("回転面", "カイテンメン", "カイテンメン", "名詞,一般"),
            (
                "公職追放",
                "コウショクツイホウ",
                "コーショクツイホー",
                "名詞,サ変接続",
            ),
            (
                "立教女学院",
                "リッキョウジョガクイン",
                "リッキョージョガクイン",
                "名詞,固有名詞,組織",
            ),
        ] {
            for text in [
                word.to_string(),
                format!("{word}の資料を読む。"),
                format!("{word}を調べる。"),
            ] {
                let tokens = analyzer.try_tokenize(&text).unwrap();
                let word_tokens = tokens
                    .iter()
                    .take_while(|t| t.end <= word.len())
                    .collect::<Vec<_>>();
                assert_eq!(
                    word_tokens.last().map(|t| t.end),
                    Some(word.len()),
                    "{name}: {text}: {tokens:?}"
                );
                assert!(word_tokens.iter().all(|t| t.is_known), "{name}: {text}");
                assert_eq!(
                    word_tokens
                        .iter()
                        .map(|t| t.reading.as_ref())
                        .collect::<String>(),
                    reading,
                    "{name}: {text}"
                );
                assert_eq!(
                    word_tokens
                        .iter()
                        .map(|t| t.pronunciation.as_ref())
                        .collect::<String>(),
                    pronunciation,
                    "{name}: {text}"
                );
                assert!(
                    word_tokens.iter().any(|t| t.pos.starts_with(pos)),
                    "{name}: {text}: {tokens:?}"
                );
                if word != "立教女学院" {
                    assert!(
                        word_tokens
                            .iter()
                            .all(|t| !t.pos.starts_with("名詞,固有名詞")),
                        "{name}: {text}: {tokens:?}"
                    );
                }
                for token in &tokens {
                    assert_eq!(&text[token.start..token.end], token.surface.as_ref());
                }
            }
        }
        for text in [
            "通信社調べによると、参加者は十人です。",
            "興行通信社調べ、資料を読む。",
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            let token = tokens
                .iter()
                .find(|t| t.surface.as_ref() == "調べ")
                .unwrap();
            assert!(token.pos.starts_with("名詞"), "{name}: {text}: {tokens:?}");
        }
        let tokens = analyzer
            .try_tokenize("回転曲面と二酸化硫黄を調べる。")
            .unwrap();
        for (surface, reading) in [
            ("回転曲面", "カイテンキョクメン"),
            ("二酸化硫黄", "ニサンカイオウ"),
        ] {
            let token = tokens
                .iter()
                .find(|t| t.surface.as_ref() == surface)
                .unwrap();
            assert_eq!(token.reading.as_ref(), reading, "{name}: {tokens:?}");
        }
    }
}

#[test]
#[ignore = "配布辞書が必要"]
fn test_distributed_symbolic_words_and_parenthetical_annotations() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = Analyzer::load(format!("dict/{name}.hsd")).unwrap();
        for (text, surface, pronunciation) in [
            ("C++を調べる", "C++", "シープラスプラス"),
            ("C#を調べる", "C#", "シーシャープ"),
            ("(笑)", "(笑)", "ワライ"),
            ("（笑）", "（笑）", "ワライ"),
            ("(笑)で終わる。", "(笑)", "ワライ"),
            ("（笑）と書く。", "（笑）", "ワライ"),
            ("笑さん", "笑", "エミ"),
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            let token = tokens
                .iter()
                .find(|token| &*token.surface == surface)
                .unwrap();
            assert!(token.is_known, "{name}: {text}");
            assert_eq!(&*token.pronunciation, pronunciation, "{name}: {text}");
            assert_eq!(&text[token.start..token.end], surface);
        }
    }
}

#[test]
#[ignore = "配布辞書が必要"]
fn test_distributed_kana_counters_and_reading_boundaries() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (text, surfaces) in [
            ("もうすでに氷が溶けた。", vec!["もう", "すでに", "氷"]),
            (
                "出発はくがつよっかです。",
                vec!["出発", "は", "くがつ", "よっか", "です"],
            ),
            (
                "月にいっかい餌を替える。",
                vec!["月", "に", "いっかい", "餌"],
            ),
            (
                "黄色い箱を十二こ積む。",
                vec!["黄色い", "箱", "を", "十", "二", "こ"],
            ),
            ("もうしまってある。", vec!["もう", "しまっ", "て"]),
            ("くがつはつかの予定。", vec!["くがつ", "はつか", "の"]),
            (
                "三がつついたちからくがつはつかまで。",
                vec!["三", "がつ", "ついたち", "から", "くがつ", "はつか"],
            ),
            ("気がつく。", vec!["気", "が", "つく"]),
            ("塩はつかわない。", vec!["塩", "は", "つかわ", "ない"]),
            ("がつがつ食べる。", vec!["がつがつ", "食べる"]),
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            assert_eq!(
                tokens
                    .iter()
                    .take(surfaces.len())
                    .map(|t| t.surface.as_ref())
                    .collect::<Vec<_>>(),
                surfaces,
                "{name}: {text}"
            );
            for token in &tokens {
                assert_eq!(&text[token.start..token.end], token.surface.as_ref());
            }
        }
        for (word, reading) in [
            ("髙", "タカ"),
            ("進化形", "シンカケイ"),
            ("仲良しこよし", "ナカヨシコヨシ"),
        ] {
            let tokens = analyzer.try_tokenize(word).unwrap();
            assert_eq!(tokens.len(), 1, "{name}: {word}");
            assert!(tokens[0].is_known);
            assert_eq!(tokens[0].reading.as_ref(), reading);
            assert_eq!(tokens[0].pronunciation.as_ref(), reading);
        }
        for word in ["説明責任", "職務記述書", "リマインダー", "キャパシティ"]
        {
            let tokens = analyzer.try_tokenize(word).unwrap();
            assert_eq!(tokens.len(), 1, "{name}: {word}");
            assert_eq!(tokens[0].pos.as_ref(), "名詞,一般,*,*");
        }
        for (text, surface, pos) in [
            ("くじを引く。", "くじ", "名詞,一般"),
            ("ロープをよじ登る。", "よじ登る", "動詞,自立"),
            ("薄手の紙を切る。", "薄手", "名詞"),
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            let token = tokens
                .iter()
                .find(|t| t.surface.as_ref() == surface)
                .unwrap();
            assert!(token.pos.starts_with(pos), "{name}: {text}");
        }
        let tokens = analyzer.try_tokenize("ひどく冷えた。").unwrap();
        assert!(tokens[0].pos.starts_with("形容詞") || tokens[0].pos.starts_with("副詞"));
    }
}

/// ビルダーを .hsd に書き出す
fn write_hsd(builder: &DictBuilder, path: &std::path::Path) {
    builder
        .write_hsd(path, &builder.write_options(), |_, _| {})
        .unwrap();
}

/// テスト用の辞書を構築するヘルパー
fn build_test_dictionary() -> Dictionary {
    test_builder().build().unwrap()
}

/// テスト用の辞書のビルダー
fn test_builder() -> DictBuilder {
    let mut builder = DictBuilder::new();
    let words = vec![
        ("私", 1, 1, 3000, "名詞,代名詞,一般,*", "ワタシ", "ワタシ"),
        ("は", 2, 2, 4000, "助詞,係助詞,*,*", "ハ", "ワ"),
        ("猫", 3, 3, 3500, "名詞,一般,*,*", "ネコ", "ネコ"),
        ("です", 4, 4, 4000, "助動詞,*,*,*", "デス", "デス"),
        (
            "東京",
            5,
            5,
            2500,
            "名詞,固有名詞,地域,一般",
            "トウキョウ",
            "トーキョー",
        ),
        ("都", 6, 6, 5000, "名詞,接尾,地域,*", "ト", "ト"),
        (
            "東京都",
            7,
            7,
            2000,
            "名詞,固有名詞,地域,一般",
            "トウキョウト",
            "トーキョート",
        ),
        ("に", 8, 8, 4000, "助詞,格助詞,一般,*", "ニ", "ニ"),
        ("住む", 9, 9, 4500, "動詞,自立,*,*", "スム", "スム"),
        ("住ん", 9, 9, 4500, "動詞,自立,*,*", "スン", "スン"),
        ("で", 10, 10, 4000, "助詞,接続助詞,*,*", "デ", "デ"),
        ("いる", 11, 11, 4500, "動詞,非自立,*,*", "イル", "イル"),
        ("人", 12, 12, 3000, "名詞,一般,*,*", "ヒト", "ヒト"),
        ("が", 13, 13, 4000, "助詞,格助詞,一般,*", "ガ", "ガ"),
        ("多い", 14, 14, 4000, "形容詞,自立,*,*", "オオイ", "オーイ"),
    ];

    for (surface, lid, rid, cost, pos, reading, pronunciation) in words {
        builder.add_entry(DictEntry {
            surface: surface.into(),
            left_id: lid,
            right_id: rid,
            cost,
            pos: pos.into(),
            base_form: surface.into(),
            reading: reading.into(),
            pronunciation: pronunciation.into(),
            ..Default::default()
        });
    }

    builder
}

// ==========================================================================
// 基本的なインテグレーションテスト
// ==========================================================================

#[test]
fn test_end_to_end_tokenize() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let tokens = analyzer.tokenize("私は猫です");

    let surfaces: Vec<&str> = tokens.iter().map(|t| &*t.surface).collect();
    assert_eq!(surfaces, vec!["私", "は", "猫", "です"]);
}

#[test]
fn test_end_to_end_mecab_format() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let tokens = analyzer.tokenize("私は猫です");
    let output = format_mecab(&tokens);

    assert!(output.starts_with("私\t"));
    assert!(output.contains("名詞,代名詞"));
    assert!(output.ends_with("EOS\n"));
    // Should contain 4 token lines + EOS
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 5); // 4 tokens + EOS
}

#[cfg(feature = "cli")]
#[test]
fn test_cli_tokenize_mecab_keeps_nine_csv_columns() {
    let tmp = tempfile::tempdir().unwrap();
    let csv = tmp.path().join("words.csv");
    std::fs::write(
        &csv,
        concat!(
            "東京,0,0,0,名詞,固有名詞,地域,\"a,\"\"b\"\"\",*,*,東京,トウキョウ,トーキョー\n",
            "猫,0,0,0,名詞\n",
            "牛,0,0,0,名詞,,動物,,,,牛,ウシ,ウシ\n",
            "犬,0,0,0,名詞,*,*,*\n",
        ),
    )
    .unwrap();
    let mut builder = DictBuilder::new();
    builder.add_csv(&csv).unwrap();
    let dict = tmp.path().join("test.hsd");
    write_hsd(&builder, &dict);
    let (ok, out, err) = run_cli_tokenize(&dict, &["-j", "1"], "東京\n猫\n牛\n犬\n".as_bytes());
    assert!(ok, "{err}");
    let mut lines = std::str::from_utf8(&out).unwrap().lines();
    for (surface, expected) in [
        (
            "東京",
            [
                "名詞",
                "固有名詞",
                "地域",
                "a,\"b\"",
                "*",
                "*",
                "東京",
                "トウキョウ",
                "トーキョー",
            ],
        ),
        ("猫", ["名詞", "*", "*", "*", "*", "*", "猫", "*", "*"]),
        (
            "牛",
            ["名詞", "*", "動物", "*", "*", "*", "牛", "ウシ", "ウシ"],
        ),
        ("犬", ["名詞", "*", "*", "*", "*", "*", "犬", "*", "*"]),
    ] {
        let (word, features) = lines.next().unwrap().split_once('\t').unwrap();
        assert_eq!(word, surface);
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(features.as_bytes());
        let fields = reader.records().next().unwrap().unwrap();
        assert_eq!(fields.iter().collect::<Vec<_>>(), expected, "{surface}");
        assert_eq!(lines.next(), Some("EOS"));
    }
    assert_eq!(lines.next(), None);
}

#[test]
fn test_end_to_end_wakachi_format() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let tokens = analyzer.tokenize("私は猫です");
    let output = format_wakachi(&tokens);
    assert_eq!(output, "私 は 猫 です");
}

// ==========================================================================
// mmap辞書ラウンドトリップ
// ==========================================================================

#[test]
fn test_mmap_roundtrip_full_pipeline() {
    let tmp = std::env::temp_dir().join("hasami_integration_test.hsd");
    write_hsd(&test_builder(), &tmp);

    // Load and tokenize via mmap path
    let mut analyzer = Analyzer::load(&tmp).unwrap();
    let tokens = analyzer.tokenize("私は猫です");

    let surfaces: Vec<&str> = tokens.iter().map(|t| &*t.surface).collect();
    assert_eq!(surfaces, vec!["私", "は", "猫", "です"]);

    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn test_mmap_roundtrip_preserves_metadata() {
    let tmp = std::env::temp_dir().join("hasami_integration_meta.hsd");
    write_hsd(&test_builder(), &tmp);
    let loaded = Dictionary::load(&tmp).unwrap();

    // Verify all entries survive roundtrip
    assert_eq!(loaded.entry_count(), test_builder().entry_count());

    // Verify specific entry data
    loaded
        .for_each_entry(|e| {
            assert!(!e.surface.is_empty(), "Entry has empty surface");
            assert!(!e.pos.is_empty(), "Entry {} has empty POS", e.surface);
            Ok(())
        })
        .unwrap();

    let _ = std::fs::remove_file(&tmp);
}

// ==========================================================================
// 埋め込んだ辞書（include_hsd! と from_static）
// ==========================================================================

/// 利用側のクレートから展開できる。パスはこのファイルからの相対パス
static EMBEDDED_FILE: &[u8] = hasami::include_hsd!("../Cargo.toml");

#[test]
fn test_include_hsd_from_another_crate() {
    assert_eq!(EMBEDDED_FILE, include_bytes!("../Cargo.toml"));
    assert_eq!(EMBEDDED_FILE.as_ptr().addr() % 64, 0);
    assert!(matches!(
        Dictionary::from_static(EMBEDDED_FILE),
        Err(hasami::DictError::NotHsd)
    ));
}

#[test]
fn test_from_static_full_pipeline() {
    let tmp = std::env::temp_dir().join(format!(
        "hasami_integration_static_{}.hsd",
        std::process::id()
    ));
    write_hsd(&test_builder(), &tmp);
    let bytes = std::fs::read(&tmp).unwrap();

    // 実行ファイルに埋め込んだ辞書の代わりに、8 バイト境界の 'static なバッファに置く
    let words: &'static mut [u64] =
        Box::leak(vec![0u64; bytes.len().div_ceil(8)].into_boxed_slice());
    let embedded: &'static mut [u8] = &mut bytemuck::cast_slice_mut(words)[..bytes.len()];
    embedded.copy_from_slice(&bytes);
    let embedded: &'static [u8] = embedded;

    let mut from_static = Analyzer::from_dict(Dictionary::from_static(embedded).unwrap());
    let mut from_file = Analyzer::load(&tmp).unwrap();
    for text in ["私は猫です", "東京都に住んでいる", "未知語XYZ"] {
        assert_eq!(
            format_mecab(&from_static.tokenize(text)),
            format_mecab(&from_file.tokenize(text))
        );
    }
    let _ = std::fs::remove_file(&tmp);
}

// ==========================================================================
// 文分割テスト
// ==========================================================================

#[test]
fn test_sentence_splitting() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    let tokens = analyzer.tokenize("私は猫です。私は猫です。");
    let reconstructed: String = tokens.iter().map(|t| &*t.surface).collect();
    assert_eq!(reconstructed, "私は猫です。私は猫です。");
}

#[test]
fn test_multiple_sentence_boundaries() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    let tokens = analyzer.tokenize("猫！猫？猫。");
    let reconstructed: String = tokens.iter().map(|t| &*t.surface).collect();
    assert_eq!(reconstructed, "猫！猫？猫。");
}

#[test]
fn test_newline_as_boundary() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    // 改行は区間の区切りで、トークンにしない（MeCab と同じく空白として読み飛ばす）
    let tokens = analyzer.tokenize("猫\n猫");
    let spans: Vec<(&str, usize, usize)> = tokens
        .iter()
        .map(|t| (&*t.surface, t.start, t.end))
        .collect();
    assert_eq!(spans, [("猫", 0, 3), ("猫", 4, 7)]);
}

// ==========================================================================
// トークン位置の正確性
// ==========================================================================

#[test]
fn test_token_byte_positions_correct() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    let input = "私は猫です";
    let tokens = analyzer.tokenize(input);

    // Check continuity - no gaps or overlaps
    let mut expected_start = 0;
    for t in &tokens {
        assert_eq!(t.start, expected_start, "Gap at byte {}", expected_start);
        assert!(t.end > t.start, "Zero-length token");
        assert_eq!(&*t.surface, &input[t.start..t.end], "Surface mismatch");
        expected_start = t.end;
    }
    assert_eq!(expected_start, input.len(), "Tokens don't cover full input");
}

#[test]
fn test_token_positions_with_sentence_boundary() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    let input = "猫。猫";
    let tokens = analyzer.tokenize(input);

    let mut expected_start = 0;
    for t in &tokens {
        assert_eq!(t.start, expected_start);
        assert_eq!(&*t.surface, &input[t.start..t.end]);
        expected_start = t.end;
    }
    assert_eq!(expected_start, input.len());
}

// ==========================================================================
// 未知語処理
// ==========================================================================

#[test]
fn test_all_unknown_words() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    let tokens = analyzer.tokenize("ABCDEFG");
    assert!(!tokens.is_empty());
    let reconstructed: String = tokens.iter().map(|t| &*t.surface).collect();
    assert_eq!(reconstructed, "ABCDEFG");

    // All should be unknown
    for t in &tokens {
        assert!(!t.is_known, "Expected unknown for '{}'", &*t.surface);
    }
}

#[test]
fn test_mixed_known_unknown() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    let tokens = analyzer.tokenize("私はDOGです");
    let reconstructed: String = tokens.iter().map(|t| &*t.surface).collect();
    assert_eq!(reconstructed, "私はDOGです");

    // 私, は, です should be known
    assert!(tokens.first().unwrap().is_known);
}

#[test]
fn test_emoji_as_unknown() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    let tokens = analyzer.tokenize("猫🐱");
    let reconstructed: String = tokens.iter().map(|t| &*t.surface).collect();
    assert_eq!(reconstructed, "猫🐱");
}

// ==========================================================================
// エッジケース
// ==========================================================================

#[test]
fn test_empty_string() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    assert!(analyzer.tokenize("").is_empty());
}

#[test]
fn test_single_known_char() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let tokens = analyzer.tokenize("猫");
    assert_eq!(tokens.len(), 1);
    assert_eq!(&*tokens[0].surface, "猫");
}

#[test]
fn test_single_unknown_char() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let tokens = analyzer.tokenize("X");
    assert_eq!(tokens.len(), 1);
    assert!(!tokens[0].is_known);
}

#[test]
fn test_very_long_input() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let input = "私は猫です。".repeat(100);
    let tokens = analyzer.tokenize(&input);
    let reconstructed: String = tokens.iter().map(|t| &*t.surface).collect();
    assert_eq!(reconstructed, input);
}

#[test]
fn test_numbers_only() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let tokens = analyzer.tokenize("12345");
    assert!(!tokens.is_empty());
    let reconstructed: String = tokens.iter().map(|t| &*t.surface).collect();
    assert_eq!(reconstructed, "12345");
}

#[test]
fn test_whitespace_only() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    // 半角空白はトークンにしない（MeCab と同じ）
    let tokens = analyzer.tokenize("   ");
    assert!(tokens.is_empty());
}

#[test]
fn test_symbols_only() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let tokens = analyzer.tokenize("!!!");
    assert!(!tokens.is_empty());
}

// ==========================================================================
// バッチ処理
// ==========================================================================

#[test]
fn test_batch_tokenize() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let inputs = vec!["私は猫です", "東京都に", ""];
    let results = analyzer.tokenize_batch(&inputs);

    assert_eq!(results.len(), 3);
    assert_eq!(results[0].len(), 4); // 私 は 猫 です
    assert!(!results[1].is_empty());
    assert!(results[2].is_empty());
}

// ==========================================================================
// ワークスペース再利用の一貫性
// ==========================================================================

#[test]
fn test_workspace_reuse_produces_consistent_results() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    let inputs = [
        "私は猫です",
        "東京都に住んでいる",
        "猫が多い",
        "",
        "ABCDEF",
        "私は猫です",
    ];

    let first_results: Vec<Vec<String>> = inputs
        .iter()
        .map(|input| {
            analyzer
                .tokenize(input)
                .iter()
                .map(|t| t.surface.to_string())
                .collect()
        })
        .collect();

    // Run again - should produce identical results
    let second_results: Vec<Vec<String>> = inputs
        .iter()
        .map(|input| {
            analyzer
                .tokenize(input)
                .iter()
                .map(|t| t.surface.to_string())
                .collect()
        })
        .collect();

    assert_eq!(first_results, second_results);
}

// ==========================================================================
// 辞書マージ（ラウンドトリップ）
// ==========================================================================

#[test]
fn test_dict_merge_roundtrip() {
    // Build base dictionary
    let mut builder1 = DictBuilder::new();
    builder1.add_entry(DictEntry {
        surface: "猫".into(),
        left_id: 1,
        right_id: 1,
        cost: 3000,
        pos: "名詞,一般,*,*".into(),
        base_form: "猫".into(),
        reading: "ネコ".into(),
        pronunciation: "ネコ".into(),
        ..Default::default()
    });
    let tmp1 = std::env::temp_dir().join("hasami_merge_base.hsd");
    write_hsd(&builder1, &tmp1);

    // Load and merge with new entry
    let mut builder2 = DictBuilder::new();
    builder2.load_hsd(&tmp1).unwrap();
    builder2.add_entry(DictEntry {
        surface: "犬".into(),
        left_id: 2,
        right_id: 2,
        cost: 3000,
        pos: "名詞,一般,*,*".into(),
        base_form: "犬".into(),
        reading: "イヌ".into(),
        pronunciation: "イヌ".into(),
        ..Default::default()
    });
    assert_eq!(builder2.entry_count(), 2);

    let tmp2 = std::env::temp_dir().join("hasami_merge_result.hsd");
    write_hsd(&builder2, &tmp2);

    let loaded = Dictionary::load(&tmp2).unwrap();
    assert_eq!(loaded.entry_count(), 2);

    let _ = std::fs::remove_file(&tmp1);
    let _ = std::fs::remove_file(&tmp2);
}

// ==========================================================================
// Token フィールドの完全性
// ==========================================================================

#[test]
fn test_token_all_fields_populated() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let tokens = analyzer.tokenize("私は猫です");

    for t in &tokens {
        assert!(!t.surface.is_empty(), "surface is empty");
        assert!(!t.pos.is_empty(), "pos is empty for '{}'", &*t.surface);
        assert!(t.end > t.start, "invalid range for '{}'", &*t.surface);
        // Known words should have base_form
        if t.is_known {
            assert!(
                !t.base_form.is_empty(),
                "base_form empty for known word '{}'",
                &*t.surface
            );
        }
    }
}

#[test]
fn test_known_token_reading() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let tokens = analyzer.tokenize("私は猫です");

    let watashi = &tokens[0];
    assert_eq!(&*watashi.reading, "ワタシ");
    assert_eq!(&*watashi.pronunciation, "ワタシ");
}

#[test]
fn test_unknown_alpha_token_has_kana_reading() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    let tokens = analyzer.tokenize("XYZ");

    for t in &tokens {
        if !t.is_known && t.surface.chars().all(|c| c.is_ascii_alphabetic()) {
            assert!(
                !t.reading.is_empty(),
                "Unknown alpha word '{}' should have kana reading",
                &*t.surface
            );
            assert!(
                !t.pronunciation.is_empty(),
                "Unknown alpha word '{}' should have kana pronunciation",
                &*t.surface
            );
        }
    }
}

#[test]
fn test_unknown_kana_token_has_kana_reading() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    // 辞書に無い仮名語でも、表層形から読みを補完できる
    let tokens = analyzer.tokenize("ングゖー");

    for t in &tokens {
        assert!(
            !t.reading.is_empty(),
            "Kana word '{}' should have kana reading",
            &*t.surface
        );
        assert!(
            !t.pronunciation.is_empty(),
            "Kana word '{}' should have kana pronunciation",
            &*t.surface
        );
    }
    let joined: String = tokens.iter().map(|t| t.reading.to_string()).collect();
    assert_eq!(joined, "ングヶー", "ひらがなはカタカナに写像される");
}

#[test]
fn test_unit_reading_after_number() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    // 数字 + 単位文字の場合、単位読みになること
    let tokens = analyzer.tokenize("100W");
    let w_token = tokens.iter().find(|t| &*t.surface == "W");
    assert!(w_token.is_some(), "Should have a W token");
    assert_eq!(&*w_token.unwrap().reading, "ワット");

    let tokens = analyzer.tokenize("5A");
    let a_token = tokens.iter().find(|t| &*t.surface == "A");
    assert!(a_token.is_some(), "Should have an A token");
    assert_eq!(&*a_token.unwrap().reading, "アンペア");

    let tokens = analyzer.tokenize("12V");
    let v_token = tokens.iter().find(|t| &*t.surface == "V");
    assert!(v_token.is_some(), "Should have a V token");
    assert_eq!(&*v_token.unwrap().reading, "ボルト");
}

#[test]
fn test_unit_reading_not_after_punctuation() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    // 読点・句点は桁区切りの「1,000」と同じ文字だが数字ではない。
    // 数字扱いすると直後の英字に単位読みが付き、「,Aさん」が「アンペアさん」になる
    for text in [",A", ".A"] {
        let tokens = analyzer.tokenize(text);
        let a_token = tokens.iter().find(|t| &*t.surface == "A");
        assert!(a_token.is_some(), "Should have an A token in {text}");
        assert_eq!(&*a_token.unwrap().reading, "エー", "in {text}");
    }

    // 桁区切りを含む数字の直後は従来どおり単位読みになる
    let tokens = analyzer.tokenize("1,000W");
    let w_token = tokens.iter().find(|t| &*t.surface == "W");
    assert!(w_token.is_some(), "Should have a W token");
    assert_eq!(&*w_token.unwrap().reading, "ワット");
}

#[test]
fn test_iteration_mark_repeats_previous_reading() {
    let mut builder = DictBuilder::new();
    // 「々」は記号として辞書に入っていて読みを持たない。辞書に「前々項」のような
    // 語が無いと 1 文字ずつに割れ、補完しないと「々」だけ無音になる
    builder.add_entry(entry("前", "名詞,一般,*,*", "前", "ゼン", "ゼン"));
    builder.add_entry(entry("々", "記号,一般,*,*", "々", "", ""));
    builder.add_entry(entry("項", "名詞,一般,*,*", "項", "コウ", "コー"));
    let mut analyzer = Analyzer::from_dict(builder.build().unwrap());

    let tokens = analyzer.tokenize("前々項");
    let mark = tokens
        .iter()
        .find(|t| &*t.surface == "々")
        .expect("々 token");
    assert_eq!(&*mark.pronunciation, "ゼン");
}

#[test]
fn test_alpha_reading_without_number() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);

    // 数字が前にない場合はアルファベット読み
    let tokens = analyzer.tokenize("W");
    let w_token = tokens.iter().find(|t| &*t.surface == "W");
    assert!(w_token.is_some(), "Should have a W token");
    assert_eq!(&*w_token.unwrap().reading, "ダブリュー");
}

#[test]
fn test_unknown_non_alpha_token_empty_reading() {
    let dict = build_test_dictionary();
    let mut analyzer = Analyzer::from_dict(dict);
    // 絵文字は辞書に存在しないので未知語になる
    let tokens = analyzer.tokenize("🍣");

    for t in &tokens {
        if !t.is_known {
            assert!(
                t.reading.is_empty(),
                "Unknown non-alpha word should have empty reading"
            );
        }
    }
}

// ==========================================================================
// 並行解析テスト（Clone impl で辞書共有）
// ==========================================================================

#[test]
fn test_analyzer_clone_shares_dict_and_isolates_workspace() {
    let tmp = std::env::temp_dir().join("hasami_clone_share.hsd");
    write_hsd(&test_builder(), &tmp);

    let mut a = Analyzer::load(&tmp).unwrap();
    let mut b = a.clone();

    // 両方が同じ結果を返す（辞書を共有）
    let ta: Vec<String> = a
        .tokenize("私は猫です")
        .into_iter()
        .map(|t| t.surface.to_string())
        .collect();
    let tb: Vec<String> = b
        .tokenize("私は猫です")
        .into_iter()
        .map(|t| t.surface.to_string())
        .collect();
    assert_eq!(ta, tb);
    assert_eq!(ta, vec!["私", "は", "猫", "です"]);

    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn test_concurrent_tokenize_across_threads() {
    let tmp = std::env::temp_dir().join("hasami_concurrent.hsd");
    write_hsd(&test_builder(), &tmp);

    let analyzer = Analyzer::load(&tmp).unwrap();
    analyzer.prewarm(); // 並列前に辞書のページを読み込んでおく

    let inputs = [
        "私は猫です",
        "東京都に住んでいる",
        "人が多い",
        "私は猫です。東京都に住んでいる。",
    ];

    let results = std::thread::scope(|s| {
        let handles: Vec<_> = inputs
            .iter()
            .map(|input| {
                let mut worker = analyzer.clone();
                let input = *input;
                s.spawn(move || {
                    let tokens = worker.tokenize(input);
                    tokens
                        .into_iter()
                        .map(|t| t.surface.to_string())
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    });

    // 各スレッドが入力を完全再構築できているはず
    for (input, surfaces) in inputs.iter().zip(results.iter()) {
        let reconstructed: String = surfaces.concat();
        assert_eq!(&reconstructed, input, "Reconstruction failed for {input}");
    }

    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn test_analyzer_send_and_sync() {
    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}
    assert_send::<Analyzer>();
    assert_sync::<Analyzer>();
}

#[test]
fn test_prewarm_idempotent() {
    let tmp = std::env::temp_dir().join("hasami_prewarm.hsd");
    write_hsd(&test_builder(), &tmp);

    let analyzer = Analyzer::load(&tmp).unwrap();
    // 複数回呼んでも問題ない
    analyzer.prewarm();
    analyzer.prewarm();
    analyzer.prewarm();

    let _ = std::fs::remove_file(&tmp);
}

// ==========================================================================
// 旧形式の拒否と char.def 復元テスト
// ==========================================================================

#[test]
fn test_old_format_versions_are_rejected_with_rebuild_hint() {
    // 現行のファイルの version (offset=8..12) を旧形式の番号に書き換えると、
    // 作り直しを案内するエラーで拒否する
    let tmp = std::env::temp_dir().join(format!("hasami_{}_old_version.hsd", std::process::id()));
    write_hsd(&test_builder(), &tmp);
    let original = std::fs::read(&tmp).unwrap();

    for version in [1u32, 2, 3, 4] {
        let mut bytes = original.clone();
        bytes[8..12].copy_from_slice(&version.to_le_bytes());
        std::fs::write(&tmp, &bytes).unwrap();
        let err = Analyzer::load(&tmp).err().unwrap().to_string();
        assert!(err.contains("build-dict.sh"), "{err}");
    }

    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn test_char_def_categories_control_unknown_word_grouping() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("char.def");
    for (group, expected) in [(0, "A B C"), (1, "ABC")] {
        let content = format!(
            "# categories\n\nDEFAULT 0 1 0\nALPHA 1 {group} 1 # letters\n0x0041..0x005A ALPHA\n"
        );
        std::fs::write(&path, content).unwrap();
        let mut builder = test_builder();
        builder.load_char_def(&path).unwrap();
        let mut analyzer = Analyzer::from_dict(builder.build().unwrap());
        let tokens = analyzer.tokenize("ABC");
        assert!(tokens.iter().all(|t| !t.is_known));
        assert_eq!(format_wakachi(&tokens), expected, "group={group}");
    }
}

#[test]
fn test_char_def_rejects_invalid_categories_with_location() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("char.def");
    for (line, field) in [
        ("ALPHA 1 0", "length"),
        ("ALPHA", "invoke"),
        ("ALPHA 1", "group"),
        ("ALPHA 1 0 # missing", "length"),
        ("ALPHA 2 0 1", "invoke"),
        ("ALPHA 01 0 1", "invoke"),
        ("ALPHA 1 yes 1", "group"),
        ("ALPHA 1 0 X", "length"),
        ("ALPHA 1 0 -1", "length"),
        ("ALPHA 1 0 4294967296", "length"),
    ] {
        let content = format!("# categories\n{line}\n0x0041..0x005A ALPHA\n");
        std::fs::write(&path, content).unwrap();
        let err = DictBuilder::new().load_char_def(&path).expect_err(line);
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData, "{line}");
        let message = err.to_string();
        assert!(message.contains(&format!("{}:2:", path.display())), "{err}");
        assert!(message.contains(field), "{line}: {err}");
    }
}

#[test]
fn test_char_def_roundtrip() {
    use hasami::char_class::{CharClass, CharClassifier, CharType};
    use std::collections::HashMap;

    // カスタム char.def を持つ辞書を構築
    let mut classes = HashMap::new();
    classes.insert(
        "HIRAGANA".to_string(),
        CharClass {
            name: "HIRAGANA".to_string(),
            invoke: true,
            group: false,
            length: 7, // 通常 default_japanese は length=2
        },
    );
    classes.insert(
        "KATAKANA".to_string(),
        CharClass {
            name: "KATAKANA".to_string(),
            invoke: false,
            group: true,
            length: 5,
        },
    );
    let ranges = vec![
        (0x3040, 0x309F, "HIRAGANA".to_string()),
        (0x30A0, 0x30FF, "KATAKANA".to_string()),
    ];
    let custom_classifier = CharClassifier::from_definitions(classes, ranges);

    let mut builder = DictBuilder::new();
    builder.add_entry(DictEntry {
        surface: "猫".into(),
        left_id: 1,
        right_id: 1,
        cost: 100,
        pos: "名詞,一般,*,*".into(),
        base_form: "猫".into(),
        reading: "ネコ".into(),
        pronunciation: "ネコ".into(),
        ..Default::default()
    });
    builder.set_char_classifier(custom_classifier);

    let tmp = std::env::temp_dir().join("hasami_char_def_v4.hsd");
    write_hsd(&builder, &tmp);

    let loaded = Dictionary::load(&tmp).unwrap();
    let restored = loaded.char_classifier();

    // カスタム length が復元されているか
    let h = restored.get_class("HIRAGANA").expect("HIRAGANA missing");
    assert!(h.invoke);
    assert!(!h.group);
    assert_eq!(h.length, 7);

    let k = restored.get_class("KATAKANA").expect("KATAKANA missing");
    assert!(!k.invoke);
    assert!(k.group);
    assert_eq!(k.length, 5);

    // ranges が復元され、classify_char が正しく動作するか
    assert_eq!(restored.classify_char('あ'), CharType::Hiragana);
    assert_eq!(restored.classify_char('ア'), CharType::Katakana);

    let _ = std::fs::remove_file(&tmp);
}

// ==========================================================================
// 辞書修復（壊れた発音・誤読エントリの除去）
// ==========================================================================

fn entry(
    surface: &str,
    pos: &str,
    base_form: &str,
    reading: &str,
    pronunciation: &str,
) -> DictEntry {
    DictEntry {
        surface: surface.into(),
        left_id: 1,
        right_id: 1,
        cost: 3000,
        pos: pos.into(),
        base_form: base_form.into(),
        reading: reading.into(),
        pronunciation: pronunciation.into(),
        ..Default::default()
    }
}

#[test]
fn test_repair_pronunciation_borrows_long_vowel_form() {
    let mut builder = DictBuilder::new();
    // IPAdic 由来の健全なエントリと、SudachiDict 由来の壊れたエントリが共存する状況
    builder.add_entry(entry(
        "方法",
        "名詞,一般,*,*",
        "方法",
        "ホウホウ",
        "ホーホー",
    ));
    builder.add_entry(entry("方法", "名詞,一般,*,*", "方法", "ホウホウ", "方法"));

    assert_eq!(builder.repair_pronunciation(), 1);

    let entries = builder.entries();
    // 壊れていた方は、同じ読みを持つ健全なエントリの長音表記を借用する
    assert_eq!(&*entries[1].pronunciation, "ホーホー");
    assert_eq!(&*entries[0].pronunciation, "ホーホー");
}

#[test]
fn test_repair_pronunciation_keeps_reading_over_shorter_or_longer_form() {
    let mut builder = DictBuilder::new();
    // 同じ表層形・読みに、読みどおりの発音と字数の違う古い写しが共存する状況
    builder.add_entry(entry(
        "ナトリウム",
        "名詞,一般,*,*",
        "ナトリウム",
        "ナトリウム",
        "ナトリューム",
    ));
    builder.add_entry(entry(
        "ナトリウム",
        "名詞,一般,*,*",
        "ナトリウム",
        "ナトリウム",
        "ナトリウム",
    ));
    builder.add_entry(entry(
        "ナトリウム",
        "名詞,一般,*,*",
        "ナトリウム",
        "ナトリウム",
        "ナトリウム",
    ));

    assert_eq!(builder.repair_pronunciation(), 1);

    let entries = builder.entries();
    // 字数の変わる別発音は選ばず、読みどおりの発音へそろえる
    assert_eq!(&*entries[0].pronunciation, "ナトリウム");
    // 同じ値になった発音は素性レコードで共有される
    assert_eq!(&*entries[1].pronunciation, "ナトリウム");
    assert_eq!(&*entries[2].pronunciation, "ナトリウム");
}

#[test]
fn test_repair_pronunciation_restores_ium_without_a_sibling_entry() {
    let mut builder = DictBuilder::new();
    // 同じ読みの健全なエントリが無くても、ウムの古い写しは読みどおりに戻す
    builder.add_entry(entry(
        "パラジウム",
        "名詞,一般,*,*",
        "パラジウム",
        "パラジウム",
        "パラジューム",
    ));
    builder.add_entry(entry(
        "シアン化カリウム",
        "名詞,一般,*,*",
        "シアン化カリウム",
        "シアンカカリウム",
        "シアンカカリューム",
    ));
    // 発音にュームがあっても、読みがそのとおりの語は触らない
    builder.add_entry(entry(
        "コスチューム",
        "名詞,一般,*,*",
        "コスチューム",
        "コスチューム",
        "コスチューム",
    ));
    builder.add_entry(entry(
        "ボリューム",
        "名詞,一般,*,*",
        "ボリューム",
        "ボリューム",
        "ボリューム",
    ));

    assert_eq!(builder.repair_pronunciation(), 2);

    let entries = builder.entries();
    assert_eq!(&*entries[0].pronunciation, "パラジウム");
    assert_eq!(&*entries[1].pronunciation, "シアンカカリウム");
    assert_eq!(&*entries[2].pronunciation, "コスチューム");
    assert_eq!(&*entries[3].pronunciation, "ボリューム");
}

#[test]
fn test_repair_pronunciation_keeps_same_length_notation_variant() {
    let mut builder = DictBuilder::new();
    // 四つ仮名・助詞のような字数が同じ表記の違いは、これまでどおり優先する
    builder.add_entry(entry(
        "色づく",
        "動詞,自立,*,*",
        "色づく",
        "イロヅク",
        "イロヅク",
    ));
    builder.add_entry(entry(
        "色づく",
        "動詞,自立,*,*",
        "色づく",
        "イロヅク",
        "イロズク",
    ));

    assert_eq!(builder.repair_pronunciation(), 1);

    let entries = builder.entries();
    // 字数が同じ表記の違いは、これまでどおりそちらへそろえる
    assert_eq!(&*entries[0].pronunciation, "イロズク");
    assert_eq!(&*entries[1].pronunciation, "イロズク");
}

#[test]
fn test_repair_pronunciation_uses_the_only_candidate_as_is() {
    let mut builder = DictBuilder::new();
    // 候補が 1 つだけなら、字数が変わる発音でもそのまま使う
    builder.add_entry(entry(
        "ヴァイオリン",
        "名詞,一般,*,*",
        "ヴァイオリン",
        "ヴァイオリン",
        "バイオリン",
    ));

    assert_eq!(builder.repair_pronunciation(), 0);
    assert_eq!(&*builder.entries()[0].pronunciation, "バイオリン");
}

#[test]
fn test_repair_pronunciation_falls_back_to_reading() {
    let mut builder = DictBuilder::new();
    // 借用元がない場合は読みをそのまま発音にする
    builder.add_entry(entry("案件", "名詞,一般,*,*", "案件", "アンケン", "案件"));

    assert_eq!(builder.repair_pronunciation(), 1);
    assert_eq!(&*builder.entries()[0].pronunciation, "アンケン");
}

#[test]
fn test_repair_pronunciation_composes_from_parts() {
    let mut builder = DictBuilder::new();
    // 借用元が無い複合語でも、部品の発音が辞書にあれば組み立てられる
    builder.add_entry(entry("商", "名詞,一般,*,*", "商", "ショウ", "ショー"));
    builder.add_entry(entry("材", "名詞,一般,*,*", "材", "ザイ", "ザイ"));
    builder.add_entry(entry(
        "商材",
        "名詞,一般,*,*",
        "商材",
        "ショウザイ",
        "ショウザイ",
    ));

    builder.repair_pronunciation();

    let composed = builder
        .entries()
        .iter()
        .find(|e| &*e.surface == "商材")
        .expect("商材 entry");
    assert_eq!(&*composed.pronunciation, "ショーザイ");
}

#[test]
fn test_repair_pronunciation_keeps_morpheme_boundary() {
    let mut builder = DictBuilder::new();
    // 「小売」の「コウ」は「小(コ)」と「売(ウリ)」の境界なので長音にしてはいけない。
    // かな列だけを見て「オ段 + ウ」を長音化すると「コーリ」になってしまう
    builder.add_entry(entry("小", "名詞,一般,*,*", "小", "コ", "コ"));
    builder.add_entry(entry("小", "名詞,一般,*,*", "小", "ショウ", "ショー"));
    builder.add_entry(entry("売", "名詞,一般,*,*", "売", "ウリ", "ウリ"));
    builder.add_entry(entry("小売", "名詞,一般,*,*", "小売", "コウリ", "コウリ"));

    builder.repair_pronunciation();

    let kept = builder
        .entries()
        .iter()
        .find(|e| &*e.surface == "小売")
        .expect("小売 entry");
    assert_eq!(&*kept.pronunciation, "コウリ");
}

#[test]
fn test_repair_pronunciation_keeps_ambiguous_compounds() {
    let mut builder = DictBuilder::new();
    // 「コ + ウリ」と「コウ + リ」の発音が異なるので、小売は直さない。
    for (surface, reading, pronunciation) in [
        ("小売", "コウリ", "コウリ"),
        ("商材", "ショウザイ", "ショウザイ"),
        ("小", "コ", "コ"),
        ("小", "コウ", "コー"),
        ("売", "ウリ", "ウリ"),
        ("売", "リ", "リ"),
        ("商", "ショウ", "ショー"),
        ("材", "ザイ", "ザイ"),
    ] {
        builder.add_entry(entry(
            surface,
            "名詞,一般,*,*",
            surface,
            reading,
            pronunciation,
        ));
    }

    assert_eq!(builder.repair_pronunciation(), 1);
    assert_eq!(&*builder.entries()[0].pronunciation, "コウリ");
    assert_eq!(&*builder.entries()[1].pronunciation, "ショーザイ");
}

#[test]
fn test_repair_pronunciation_ignores_hiragana_parts() {
    let mut builder = DictBuilder::new();
    // 助詞を含む「の上(ノーエ)」を部品に使うと「雲の上」が「クモノーエ」になる。
    // ひらがなを含む語は部品にしない
    builder.add_entry(entry("雲", "名詞,一般,*,*", "雲", "クモ", "クモ"));
    builder.add_entry(entry("の上", "名詞,一般,*,*", "の上", "ノウエ", "ノーエ"));
    builder.add_entry(entry(
        "雲の上",
        "名詞,一般,*,*",
        "雲の上",
        "クモノウエ",
        "クモノウエ",
    ));

    builder.repair_pronunciation();

    let kept = builder
        .entries()
        .iter()
        .find(|e| &*e.surface == "雲の上")
        .expect("雲の上 entry");
    assert_eq!(&*kept.pronunciation, "クモノウエ");
}

#[test]
fn test_repair_pronunciation_composes_general_proper_noun() {
    let mut builder = DictBuilder::new();
    // NEologd は「高品質」のような普通名詞も「固有名詞,一般」で登録している
    builder.add_entry(entry("高", "名詞,一般,*,*", "高", "コウ", "コー"));
    builder.add_entry(entry(
        "品質",
        "名詞,一般,*,*",
        "品質",
        "ヒンシツ",
        "ヒンシツ",
    ));
    builder.add_entry(entry(
        "高品質",
        "名詞,固有名詞,一般,*",
        "高品質",
        "コウヒンシツ",
        "コウヒンシツ",
    ));

    builder.repair_pronunciation();

    let composed = builder
        .entries()
        .iter()
        .find(|e| &*e.surface == "高品質")
        .expect("高品質 entry");
    assert_eq!(&*composed.pronunciation, "コーヒンシツ");
}

#[test]
fn test_repair_pronunciation_recomposes_partially_repaired() {
    let mut builder = DictBuilder::new();
    // 借用元の発音が末尾しか直っていないことがある（「機密情報」が
    // 「キミツジョウホオ」で止まる）。長音化されていない部分が残っていれば
    // 分割して組み立て直す
    builder.add_entry(entry("機密", "名詞,一般,*,*", "機密", "キミツ", "キミツ"));
    builder.add_entry(entry(
        "情報",
        "名詞,一般,*,*",
        "情報",
        "ジョウホウ",
        "ジョーホー",
    ));
    builder.add_entry(entry(
        "機密情報",
        "名詞,一般,*,*",
        "機密情報",
        "キミツジョウホウ",
        "キミツジョウホオ",
    ));

    builder.repair_pronunciation();

    let composed = builder
        .entries()
        .iter()
        .find(|e| &*e.surface == "機密情報")
        .expect("機密情報 entry");
    assert_eq!(&*composed.pronunciation, "キミツジョーホー");
}

#[test]
fn test_repair_pronunciation_composes_proper_nouns_when_it_marks_long_vowels() {
    let mut builder = DictBuilder::new();
    // 人名・地名でも、部品の読みが語全体の読みにそのまま並ぶなら長音表記を組み立てる
    builder.add_entry(entry("幸", "名詞,一般,*,*", "幸", "コウ", "コー"));
    builder.add_entry(entry("太", "名詞,一般,*,*", "太", "タ", "タ"));
    builder.add_entry(entry(
        "幸太",
        "名詞,固有名詞,人名,名",
        "幸太",
        "コウタ",
        "コウタ",
    ));

    builder.repair_pronunciation();

    let kept = builder
        .entries()
        .iter()
        .find(|e| &*e.surface == "幸太")
        .expect("幸太 entry");
    assert_eq!(&*kept.pronunciation, "コータ");
}

#[test]
fn test_repair_pronunciation_keeps_marked_long_vowels_over_raw_parts() {
    let mut builder = DictBuilder::new();
    // 部品の発音が未長音化のままなら、すでに長音表記のある発音を組み立てで戻さない
    builder.add_entry(entry("京", "名詞,一般,*,*", "京", "キョウ", "キョー"));
    builder.add_entry(entry(
        "裏町",
        "名詞,一般,*,*",
        "裏町",
        "ウラチョウ",
        "ウラチョウ",
    ));
    builder.add_entry(entry(
        "京裏町",
        "名詞,固有名詞,地域,一般",
        "京裏町",
        "キョウウラチョウ",
        "キョーウラチョー",
    ));

    builder.repair_pronunciation();

    let kept = builder
        .entries()
        .iter()
        .find(|e| &*e.surface == "京裏町")
        .expect("京裏町 entry");
    assert_eq!(&*kept.pronunciation, "キョーウラチョー");
}

#[test]
fn test_repair_pronunciation_clears_non_kana_reading() {
    let mut builder = DictBuilder::new();
    // 読みもラテン文字のままなら空にして、解析時の読み補完に委ねる
    builder.add_entry(entry(
        "Siemens",
        "名詞,固有名詞,人名,一般",
        "Siemens",
        "siemens",
        "Siemens",
    ));

    assert_eq!(builder.repair_pronunciation(), 1);
    assert_eq!(&*builder.entries()[0].reading, "");
    assert_eq!(&*builder.entries()[0].pronunciation, "");
}

#[test]
fn test_drop_conflicting_ortho_variants() {
    let mut builder = DictBuilder::new();
    // 形容詞「高い(タカイ)」と、表記ゆれ由来の名詞「高い→高位(コウイ)」
    builder.add_entry(entry("高い", "形容詞,自立,*,*", "高い", "タカイ", "タカイ"));
    builder.add_entry(entry("高い", "名詞,一般,*,*", "高位", "コウイ", "コウイ"));
    // 読みが一致する異表記は誤読にならないので残す
    builder.add_entry(entry(
        "くらい",
        "助詞,副助詞,*,*",
        "くらい",
        "クライ",
        "クライ",
    ));
    builder.add_entry(entry("くらい", "名詞,一般,*,*", "位", "クライ", "クライ"));
    // 衝突する活用語がない名詞はそのまま
    builder.add_entry(entry("高位", "名詞,一般,*,*", "高位", "コウイ", "コウイ"));

    assert_eq!(builder.drop_conflicting_ortho_variants(), 1);

    let surfaces: Vec<(&str, &str)> = builder
        .entries()
        .iter()
        .map(|e| (&*e.surface, &*e.reading))
        .collect();
    assert!(!surfaces.contains(&("高い", "コウイ")));
    assert!(surfaces.contains(&("高い", "タカイ")));
    assert!(surfaces.contains(&("くらい", "クライ")));
    assert!(surfaces.contains(&("高位", "コウイ")));
}

#[test]
fn test_short_alpha_ignores_dict_reading() {
    let mut builder = DictBuilder::new();
    // 単独英字に単位読み・略称読みが登録されていても、綴り読みを優先する
    builder.add_entry(entry("A", "名詞,一般,*,*", "A", "アンペア", "アンペア"));
    builder.add_entry(entry(
        "cs",
        "名詞,固有名詞,一般,*",
        "CS",
        "クレディスイス",
        "クレディスイス",
    ));
    // 3 文字以上の語は辞書の読みを尊重する
    builder.add_entry(entry(
        "NASA",
        "名詞,固有名詞,組織,*",
        "NASA",
        "ナサ",
        "ナサ",
    ));

    let mut analyzer = Analyzer::from_dict(builder.build().unwrap());

    let tokens = analyzer.tokenize("A");
    assert_eq!(&*tokens[0].reading, "エー");

    let tokens = analyzer.tokenize("cs");
    assert_eq!(&*tokens[0].reading, "シーエス");

    let tokens = analyzer.tokenize("NASA");
    assert_eq!(&*tokens[0].reading, "ナサ");
}

#[test]
fn test_broken_dict_reading_falls_back_to_spellout() {
    let mut builder = DictBuilder::new();
    // 読みがラテン文字のままのエントリは信用せず綴り読みにする
    builder.add_entry(entry(
        "backend",
        "名詞,一般,*,*",
        "backend",
        "backend",
        "backend",
    ));

    let mut analyzer = Analyzer::from_dict(builder.build().unwrap());
    let tokens = analyzer.tokenize("backend");
    assert_eq!(&*tokens[0].reading, "ビーエーシーケーイーエヌディー");
}

#[test]
fn test_drop_numeral_misreadings() {
    let mut builder = DictBuilder::new();
    // 漢数字だけで綴られた人名エントリは数詞に勝ってしまうので落とす
    builder.add_entry(entry("十五", "名詞,数,*,*", "十五", "ジュウゴ", "ジューゴ"));
    builder.add_entry(entry(
        "十五",
        "名詞,固有名詞,人名,名",
        "十五",
        "トウゴ",
        "トーゴ",
    ));
    // 1 文字の漢数字は対象外（人名「一(はじめ)」等との共存が必要）
    builder.add_entry(entry(
        "一",
        "名詞,固有名詞,人名,名",
        "一",
        "ハジメ",
        "ハジメ",
    ));
    // 漢数字以外を含む語は対象外
    builder.add_entry(entry(
        "十五夜",
        "名詞,固有名詞,一般,*",
        "十五夜",
        "ジュウゴヤ",
        "ジューゴヤ",
    ));

    assert_eq!(builder.drop_numeral_misreadings(), 1);

    let readings: Vec<&str> = builder.entries().iter().map(|e| &*e.reading).collect();
    assert!(!readings.contains(&"トウゴ"));
    assert!(readings.contains(&"ジュウゴ"));
    assert!(readings.contains(&"ハジメ"));
    assert!(readings.contains(&"ジュウゴヤ"));
}

#[test]
fn test_drop_glued_readings() {
    let mut builder = DictBuilder::new();
    // 読みに別名・所属・作品名がくっついた固有名詞は落とす
    for (surface, reading) in [
        ("まるお", "マルオライフライン"),
        ("ふじわら", "フジワラムービック"),
        ("クラウスシュルツ", "クラウスシュルツクラウスシュルツ"),
    ] {
        builder.add_entry(entry(
            surface,
            "名詞,固有名詞,人名,一般",
            surface,
            reading,
            reading,
        ));
    }
    // 語末の長音を省いた表記ゆれは残す
    builder.add_entry(entry(
        "オッケ",
        "名詞,固有名詞,一般,*",
        "オッケ",
        "オッケー",
        "オッケー",
    ));
    builder.add_entry(entry(
        "そだね",
        "名詞,固有名詞,一般,*",
        "そだね",
        "ソダネー",
        "ソダネー",
    ));
    // 読みが表層形どおりの語は残す
    builder.add_entry(entry(
        "まるお",
        "名詞,固有名詞,人名,姓",
        "まるお",
        "マルオ",
        "マルオ",
    ));
    // 漢字を含む表層形は読みを表層形から導けないので対象にしない
    builder.add_entry(entry(
        "丸尾",
        "名詞,固有名詞,人名,姓",
        "丸尾",
        "マルオライフライン",
        "マルオライフライン",
    ));
    // 固有名詞でない語は対象にしない
    builder.add_entry(entry("ぴち", "副詞,一般,*,*", "ぴち", "ピチッ", "ピチッ"));

    assert_eq!(builder.drop_glued_readings(), 3);

    let kept: Vec<&str> = builder.entries().iter().map(|e| &*e.reading).collect();
    assert_eq!(
        kept,
        [
            "オッケー",
            "ソダネー",
            "マルオ",
            "マルオライフライン",
            "ピチッ"
        ]
    );
}

/// 原形と活用形を付けた形容詞エントリ
fn adjective(surface: &str, base_form: &str, conj_form: &str, pronunciation: &str) -> DictEntry {
    DictEntry {
        conj_type: "形容詞・アウオ段".into(),
        conj_form: conj_form.into(),
        ..entry(
            surface,
            "形容詞,自立,*,*",
            base_form,
            pronunciation,
            pronunciation,
        )
    }
}

#[test]
fn test_drop_elongated_adjectives() {
    let mut builder = DictBuilder::new();
    // 引き伸ばしの字だけを足した形は、次の語の先頭を取り込む（「ないって」→ ないっ/て）ので落とす
    builder.add_entry(adjective("ない", "ない", "基本形", "ナイ"));
    for surface in ["ないー", "ない〜", "ない～", "ないっ", "ないッ", "ないい"] {
        builder.add_entry(adjective(surface, "ない", "基本形", "ナイー"));
    }
    // 引き伸ばした形のガル接続も同じ理由で落とす
    builder.add_entry(adjective("ないーっ", "ない", "ガル接続", "ナイーッ"));

    assert_eq!(builder.drop_elongated_adjectives(), 7);

    let surfaces: Vec<&str> = builder.entries().iter().map(|e| &*e.surface).collect();
    assert_eq!(surfaces, ["ない"]);
}

#[test]
fn test_keep_elongated_forms_that_are_not_adjectives() {
    let mut builder = DictBuilder::new();
    // 名詞の長音表記（「3Dプリンタ」→「3Dプリンター」）は実際の表記ゆれなので残す
    builder.add_entry(entry(
        "3Dプリンタ",
        "名詞,固有名詞,一般,*",
        "3Dプリンタ",
        "スリーディープリンタ",
        "スリーディープリンタ",
    ));
    builder.add_entry(entry(
        "3Dプリンター",
        "名詞,固有名詞,一般,*",
        "3Dプリンタ",
        "スリーディープリンター",
        "スリーディープリンター",
    ));
    // 引き伸ばすこと自体が語である感動詞・副詞も残す
    builder.add_entry(entry("いいい", "感動詞,*,*,*", "いいい", "イイイ", "イー"));
    builder.add_entry(entry(
        "いいいい",
        "感動詞,*,*,*",
        "いいい",
        "イイイイ",
        "イー",
    ));
    builder.add_entry(entry(
        "ううー",
        "副詞,一般,*,*",
        "ううー",
        "ウウー",
        "ウウー",
    ));
    builder.add_entry(entry(
        "ううーー",
        "副詞,一般,*,*",
        "ううー",
        "ウウーー",
        "ウウー",
    ));

    assert_eq!(builder.drop_elongated_adjectives(), 0);
    assert_eq!(builder.entries().len(), 6);
}

#[test]
fn test_keep_elongated_adjectives_without_the_plain_form() {
    let mut builder = DictBuilder::new();
    // 原形のエントリが無ければ、落とすとその語が辞書から消えるので残す
    builder.add_entry(adjective("しげないい", "しげない", "基本形", "シゲナイー"));
    // 活用した表層形は引き伸ばしではないので対象外（「ない」→「なかっ」）
    builder.add_entry(adjective("ない", "ない", "基本形", "ナイ"));
    builder.add_entry(adjective("なかっ", "ない", "連用タ接続", "ナカッ"));
    // 引き伸ばしの字以外が混じる形も対象外（「ないさ」）
    builder.add_entry(adjective("ないさ", "ない", "基本形", "ナイサ"));

    assert_eq!(builder.drop_elongated_adjectives(), 0);
    assert_eq!(builder.entries().len(), 4);
}

#[test]
fn test_keep_numeral_words_that_are_not_proper_nouns() {
    let mut builder = DictBuilder::new();
    // 漢数字で綴る一般語・副詞は数詞でなくても残す
    builder.add_entry(entry(
        "万一",
        "副詞,助詞類接続,*,*",
        "万一",
        "マンイチ",
        "マンイチ",
    ));
    builder.add_entry(entry(
        "二三",
        "名詞,副詞可能,*,*",
        "二三",
        "ニサン",
        "ニサン",
    ));
    builder.add_entry(entry(
        "八百万",
        "名詞,一般,*,*",
        "八百万",
        "ヤオヨロズ",
        "ヤオヨロズ",
    ));

    assert_eq!(builder.drop_numeral_misreadings(), 0);
    assert_eq!(builder.entries().len(), 3);
}

#[test]
fn test_drop_person_name_conflicting_with_pronoun() {
    let mut builder = DictBuilder::new();
    // 代名詞と衝突する 1 文字の人名は落とす（「何なのか」が「ガナノカ」になるのを防ぐ）
    builder.add_entry(entry("何", "名詞,代名詞,一般,*", "何", "ナニ", "ナニ"));
    builder.add_entry(entry("何", "名詞,固有名詞,人名,姓", "何", "ガ", "ガ"));
    // 代名詞と衝突しない人名はそのまま
    builder.add_entry(entry(
        "湊",
        "名詞,固有名詞,人名,名",
        "湊",
        "ミナト",
        "ミナト",
    ));
    // 2 文字以上の人名は代名詞と衝突しても対象外。実辞書にある衝突をそのまま使う
    // （代名詞「貴郎(アナタ)」と人名「貴郎(タカオ)」）
    builder.add_entry(entry(
        "貴郎",
        "名詞,代名詞,一般,*",
        "貴郎",
        "アナタ",
        "アナタ",
    ));
    builder.add_entry(entry(
        "貴郎",
        "名詞,固有名詞,人名,名",
        "貴郎",
        "タカオ",
        "タカオ",
    ));

    assert_eq!(builder.drop_conflicting_ortho_variants(), 1);

    let readings: Vec<&str> = builder.entries().iter().map(|e| &*e.reading).collect();
    assert!(!readings.contains(&"ガ"));
    assert!(readings.contains(&"ナニ"));
    assert!(readings.contains(&"ミナト"));
    assert!(readings.contains(&"アナタ"));
    assert!(readings.contains(&"タカオ"));
}

#[test]
fn test_repair_prefers_long_vowel_form_over_reading() {
    let mut builder = DictBuilder::new();
    // SudachiDict 由来のエントリは発音が読みと同じで長音表記を持たない。
    // IPAdic 由来の「リョー」を借りて長音を復元する
    builder.add_entry(entry("量", "名詞,一般,*,*", "量", "リョウ", "リョー"));
    builder.add_entry(entry("量", "名詞,接尾,一般,*", "量", "リョウ", "リョウ"));
    // 発音と読みが同じでも、他に候補がなければそのまま（「思う」を「オモー」にしない）
    builder.add_entry(entry("思う", "動詞,自立,*,*", "思う", "オモウ", "オモウ"));

    assert_eq!(builder.repair_pronunciation(), 1);

    let entries = builder.entries();
    assert_eq!(&*entries[0].pronunciation, "リョー");
    assert_eq!(&*entries[1].pronunciation, "リョー");
    assert_eq!(&*entries[2].pronunciation, "オモウ");
}

// ==========================================================================
// 削除リスト CSV（品詞で限定する 3 列目）
// ==========================================================================

/// テスト用の一時ファイルに内容を書き、パスを返す（並列実行で衝突しないよう PID を付ける）
fn write_temp(name: &str, content: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("hasami_{}_{}", std::process::id(), name));
    std::fs::write(&path, content).unwrap();
    path
}

/// 同じ表層形・読みで品詞だけ違うエントリを持つビルダー
fn builder_with_name_collisions() -> DictBuilder {
    let mut builder = DictBuilder::new();
    builder.add_entry(entry("林", "名詞,固有名詞,人名,姓", "林", "リン", "リン"));
    builder.add_entry(entry("林", "名詞,接尾,一般,*", "林", "リン", "リン"));
    builder.add_entry(entry(
        "林",
        "名詞,固有名詞,人名,姓",
        "林",
        "ハヤシ",
        "ハヤシ",
    ));
    builder
}

fn readings_with_pos(builder: &DictBuilder) -> Vec<(String, String)> {
    builder
        .entries()
        .iter()
        .map(|e| (e.reading.to_string(), e.pos.to_string()))
        .collect()
}

#[test]
fn test_remove_csv_two_columns_matches_every_pos() {
    let mut builder = builder_with_name_collisions();
    let csv = write_temp("remove_two_columns.csv", "# 既存の 2 列形式\n\n林,リン\n");

    let stats = builder.drop_entries_from_csv(&csv).unwrap();

    assert_eq!(stats.rows, 1);
    assert_eq!(stats.dropped, 2);
    assert_eq!(stats.unmatched_rows, 0);
    let rest = readings_with_pos(&builder);
    assert_eq!(
        rest,
        vec![("ハヤシ".to_string(), "名詞,固有名詞,人名,姓".to_string())]
    );
    let _ = std::fs::remove_file(&csv);
}

#[test]
fn test_remove_csv_pos_prefix_limits_removal() {
    let mut builder = builder_with_name_collisions();
    let csv = write_temp("remove_pos_prefix.csv", "林,リン,\"名詞,固有名詞,人名\"\n");

    let stats = builder.drop_entries_from_csv(&csv).unwrap();

    // 人名の「林(リン)」だけが落ち、同じ表層形・読みの接尾語と「林(ハヤシ)」は残る
    assert_eq!(stats.dropped, 1);
    let rest = readings_with_pos(&builder);
    assert!(rest.contains(&("リン".to_string(), "名詞,接尾,一般,*".to_string())));
    assert!(rest.contains(&("ハヤシ".to_string(), "名詞,固有名詞,人名,姓".to_string())));
    assert_eq!(rest.len(), 2);
    let _ = std::fs::remove_file(&csv);
}

#[test]
fn test_remove_csv_reason_does_not_affect_matching() {
    // 理由のカンマ・引用符を CSV として読み、品詞限定と別読みの保持を変えない。
    for (name, content, dropped) in [
        (
            "remove_reason.csv",
            "林,リン,\"名詞,固有名詞,人名\",\"除外方針, 別読みの\"\"ハヤシ\"\"は残す\"\n",
            1,
        ),
        (
            "remove_reason_no_pos.csv",
            "林,リン,,品詞を問わずこの読みを除く\n",
            2,
        ),
    ] {
        let mut builder = builder_with_name_collisions();
        let csv = write_temp(name, content);
        let stats = builder.drop_entries_from_csv(&csv).unwrap();
        assert_eq!(stats.rows, 1);
        assert_eq!(stats.dropped, dropped);
        assert_eq!(stats.unmatched_rows, 0);
        assert!(
            readings_with_pos(&builder)
                .contains(&("ハヤシ".to_string(), "名詞,固有名詞,人名,姓".to_string()))
        );
        let _ = std::fs::remove_file(&csv);
    }
}

#[test]
fn test_remove_csv_preserves_quoted_surfaces_and_multiline_reasons() {
    for bom in ["", "\u{feff}"] {
        let mut builder = DictBuilder::new();
        for (surface, reading) in [
            ("対象", "タイショウ"),
            ("別", "ベツ"),
            ("　別", "ベツ"),
            ("#別", "ベツ"),
        ] {
            builder.add_entry(entry(surface, "名詞,一般,*,*", surface, reading, reading));
        }
        let csv = write_temp(
            "remove_quoted.csv",
            &format!(
                "{bom}# コメント\r\n対象,タイショウ,,\"例\r\n別,ベツ,,説明\"\r\n\
                 \"　別\",ベツ\r\n\"#別\",ベツ\r\n\r\n未登録,ミトウロク\r\n"
            ),
        );
        let stats = builder.drop_entries_from_csv(&csv).unwrap();
        assert_eq!((stats.rows, stats.dropped), (4, 3));
        assert_eq!(stats.unmatched_samples, ["7: 未登録,ミトウロク"]);
        let dict = builder.build().unwrap();
        let mut exported = Vec::new();
        hasami::dict::write_lexicon_csv(&dict, &mut exported).unwrap();
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(exported.as_slice());
        let surfaces: Vec<_> = reader.records().map(|r| r.unwrap()[0].to_owned()).collect();
        assert_eq!(surfaces, ["別"]);
        std::fs::remove_file(csv).unwrap();
    }
}

#[test]
fn test_remove_csv_pos_prefix_is_element_wise() {
    let mut builder = builder_with_name_collisions();
    // 「人」は「人名」の途中までなので、要素単位の前方一致では一致しない
    let csv = write_temp(
        "remove_pos_element_wise.csv",
        "林,リン,\"名詞,固有名詞,人\"\n",
    );

    let stats = builder.drop_entries_from_csv(&csv).unwrap();

    assert_eq!(stats.dropped, 0);
    assert_eq!(stats.unmatched_rows, 1);
    assert_eq!(builder.entry_count(), 3);
    let _ = std::fs::remove_file(&csv);
}

#[test]
fn test_remove_csv_reports_unmatched_rows_with_line_numbers() {
    let mut builder = builder_with_name_collisions();
    let csv = write_temp(
        "remove_unmatched.csv",
        "# 外国人名\n\n林,リン,\"名詞,固有名詞,人名\"\n  # 字下げしたコメント\n王,ワン,\"名詞,固有名詞,人名\"\n李,リ\n",
    );

    let stats = builder.drop_entries_from_csv(&csv).unwrap();

    assert_eq!(stats.rows, 3);
    assert_eq!(stats.dropped, 1);
    assert_eq!(stats.unmatched_rows, 2);
    assert_eq!(
        stats.unmatched_samples,
        vec![
            "5: 王,ワン,\"名詞,固有名詞,人名\"".to_string(),
            "6: 李,リ".to_string()
        ]
    );
    let _ = std::fs::remove_file(&csv);
}

#[test]
fn test_remove_csv_rejects_row_without_reading() {
    let mut builder = builder_with_name_collisions();
    let csv = write_temp("remove_short_row.csv", "林,リン\n林\n");

    let err = builder.drop_entries_from_csv(&csv).unwrap_err();

    let msg = err.to_string();
    assert!(msg.contains(&format!("{}:2:", csv.display())), "{msg}");
    // エラーのときは 1 件も消さない
    assert_eq!(builder.entry_count(), 3);
    let _ = std::fs::remove_file(&csv);
}

// ==========================================================================
// 接続行列の範囲外の文脈 ID
// ==========================================================================

fn entry_with_ids(surface: &str, left_id: u16, right_id: u16) -> DictEntry {
    DictEntry {
        left_id,
        right_id,
        ..entry(surface, "名詞,一般,*,*", surface, "テスト", "テスト")
    }
}

/// left_id が 3 種類、right_id が 2 種類の接続行列
fn small_matrix() -> hasami::dict::ConnectionMatrix {
    hasami::dict::ConnectionMatrix::zeros(3, 2)
}

#[test]
fn test_drop_invalid_context_ids() {
    let mut builder = DictBuilder::new();
    builder.add_entry(entry_with_ids("有効", 2, 1));
    builder.add_entry(entry_with_ids("左が範囲外", 3, 1));
    builder.add_entry(entry_with_ids("右が範囲外", 0, 2));

    // 接続行列が無ければ判定できないので何もしない
    assert_eq!(builder.drop_invalid_context_ids(), 0);

    builder.set_matrix(small_matrix());
    assert_eq!(builder.drop_invalid_context_ids(), 2);
    let surfaces: Vec<&str> = builder.entries().iter().map(|e| &*e.surface).collect();
    assert_eq!(surfaces, vec!["有効"]);
    assert!(builder.check_context_ids().is_ok());
}

#[test]
fn test_check_context_ids_reports_out_of_range_entries() {
    let mut builder = DictBuilder::new();
    builder.add_entry(entry_with_ids("有効", 2, 1));
    builder.add_entry(entry_with_ids("範囲外", 5, 1));
    // 接続行列が無ければ検査しない
    assert!(builder.check_context_ids().is_ok());

    builder.set_matrix(small_matrix());
    let msg = builder.check_context_ids().unwrap_err().to_string();
    assert!(msg.contains("1 entries have context IDs"), "{msg}");
    assert!(msg.contains("範囲外"), "{msg}");
    assert!(msg.contains("--drop-invalid-context-ids"), "{msg}");
}

#[test]
fn test_check_context_ids_covers_unknown_word_templates() {
    let mut builder = DictBuilder::new();
    builder.set_matrix(small_matrix());
    let unk = write_temp("unk_out_of_range.def", "DEFAULT,5,1,100,名詞,一般,*,*\n");
    builder.load_unk(&unk).unwrap();

    let msg = builder.check_context_ids().unwrap_err().to_string();
    assert!(msg.contains("unknown-word template DEFAULT"), "{msg}");
    let _ = std::fs::remove_file(&unk);
}

#[test]
fn test_add_csv_rejects_out_of_range_ids_with_line_number() {
    let csv = write_temp(
        "lex_out_of_range.csv",
        "猫,1,1,100,名詞,一般,*,*,*,*,猫,ネコ,ネコ\n犬,1,7,100,名詞,一般,*,*,*,*,犬,イヌ,イヌ\n",
    );

    // 接続行列が無ければ範囲を判定できないので読み込める
    let mut without_matrix = DictBuilder::new();
    without_matrix.add_csv(&csv).unwrap();
    assert_eq!(without_matrix.entry_count(), 2);

    let mut builder = DictBuilder::new();
    builder.set_matrix(small_matrix());
    let msg = builder.add_csv(&csv).unwrap_err().to_string();
    assert!(msg.contains(&format!("{}:2:", csv.display())), "{msg}");
    assert!(msg.contains("right_id=7"), "{msg}");
    let _ = std::fs::remove_file(&csv);
}

// ==========================================================================
// export（.hsd → MeCab 形式 CSV）
// ==========================================================================

#[test]
fn test_export_roundtrip_through_add_csv() {
    let mut builder = DictBuilder::new();
    let originals = vec![
        DictEntry {
            left_id: 3,
            right_id: 4,
            cost: -120,
            ..entry(
                "東京",
                "名詞,固有名詞,地域,一般",
                "東京",
                "トウキョウ",
                "トーキョー",
            )
        },
        // 表層形・品詞に区切り文字を含む語（半角カンマの読点）
        entry(",", "記号,読点,*,*", ",", "、", "、"),
        // 原形が表層形と違い、活用型・活用形を持つ語
        DictEntry {
            conj_type: "一段".into(),
            conj_form: "連用形".into(),
            ..entry("食べ", "動詞,自立,*,*", "食べる", "タベ", "タベ")
        },
        // 読み・発音が空の語
        entry("backend", "名詞,一般,*,*", "backend", "", ""),
        // 引用符を含む語
        entry(
            "\"引用\"",
            "記号,一般,*,*",
            "\"引用\"",
            "インヨウ",
            "インヨー",
        ),
    ];
    for e in &originals {
        builder.add_entry(e.clone());
    }
    let hsd = std::env::temp_dir().join(format!("hasami_{}_export.hsd", std::process::id()));
    write_hsd(&builder, &hsd);

    let loaded = Dictionary::load(&hsd).unwrap();
    let mut buf = Vec::new();
    assert_eq!(
        hasami::dict::write_lexicon_csv(&loaded, &mut buf).unwrap(),
        5
    );
    let csv = write_temp("export_roundtrip.csv", std::str::from_utf8(&buf).unwrap());

    let mut restored = DictBuilder::new();
    restored.add_csv(&csv).unwrap();

    let key = |e: &DictEntry| {
        (
            e.surface.to_string(),
            e.left_id,
            e.right_id,
            e.cost,
            e.pos.to_string(),
            e.conj_type.to_string(),
            e.conj_form.to_string(),
            e.base_form.to_string(),
            e.reading.to_string(),
            e.pronunciation.to_string(),
        )
    };
    // 活用型・活用形が無い語は `*` で書き出され、`*` のまま読み戻る
    let originals: Vec<DictEntry> = originals
        .into_iter()
        .map(|e| DictEntry {
            conj_type: if e.conj_type.is_empty() {
                "*".into()
            } else {
                e.conj_type
            },
            conj_form: if e.conj_form.is_empty() {
                "*".into()
            } else {
                e.conj_form
            },
            ..e
        })
        .collect();
    let mut expected: Vec<_> = originals.iter().map(key).collect();
    let mut actual: Vec<_> = restored.entries().iter().map(key).collect();
    expected.sort();
    actual.sort();
    assert_eq!(actual, expected);

    let _ = std::fs::remove_file(&hsd);
    let _ = std::fs::remove_file(&csv);
}

#[test]
fn test_export_keeps_group_order_and_four_pos_columns() {
    let mut builder = DictBuilder::new();
    builder.add_entry(DictEntry {
        left_id: 1,
        right_id: 2,
        cost: i16::MIN,
        ..entry("は", "名詞", "葉", "ハ", "ハ")
    });
    builder.add_entry(DictEntry {
        left_id: 2,
        right_id: 1,
        cost: i16::MAX,
        ..entry("は", "助詞,係助詞,*,*,補足", "は", "ハ", "ワ")
    });
    let dict = builder.build().unwrap();
    let mut csv = Vec::new();
    assert_eq!(hasami::dict::write_lexicon_csv(&dict, &mut csv).unwrap(), 2);
    assert_eq!(
        String::from_utf8(csv).unwrap(),
        concat!(
            "は,1,2,-32768,名詞,*,*,*,*,*,葉,ハ,ハ\n",
            "は,2,1,32767,助詞,係助詞,*,\"*,補足\",*,*,は,ハ,ワ\n",
        )
    );
}

#[test]
fn test_export_keeps_kana_utf8_and_omitted_fields_separate() {
    let mut builder = DictBuilder::new();
    // 同じ群の中で、3 列とも異なるカタカナ、UTF-8、短い読みと省略した列を順に出す。
    for (base, reading, pronunciation) in [
        ("カタカナ", "カナヨミ", "カナヨミー"),
        ("原,形", "よみ", "発音"),
        ("語", "ゴ", "ゴ"),
    ] {
        builder.add_entry(entry("語", "名詞", base, reading, pronunciation));
    }
    let dict = builder.build().unwrap();
    let mut csv = Vec::new();
    assert_eq!(hasami::dict::write_lexicon_csv(&dict, &mut csv).unwrap(), 3);
    assert_eq!(
        String::from_utf8(csv).unwrap(),
        concat!(
            "語,1,1,3000,名詞,*,*,*,*,*,カタカナ,カナヨミ,カナヨミー\n",
            "語,1,1,3000,名詞,*,*,*,*,*,\"原,形\",よみ,発音\n",
            "語,1,1,3000,名詞,*,*,*,*,*,語,ゴ,ゴ\n",
        )
    );
}

#[test]
fn test_export_preserves_io_errors() {
    use std::io::{self, ErrorKind, Write};

    struct FailingWriter {
        fail_on_flush: bool,
    }
    impl Write for FailingWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.fail_on_flush {
                Ok(buf.len())
            } else {
                Err(ErrorKind::BrokenPipe.into())
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(ErrorKind::PermissionDenied.into())
        }
    }

    // CSV の内部バッファを超え、最後の flush より前にも書き込みが発生する量にする。
    let mut builder = DictBuilder::new();
    for cost in 0..500 {
        builder.add_entry(DictEntry {
            cost,
            ..entry(
                "東京",
                "名詞,固有名詞,地域,一般",
                "東京",
                "トウキョウ",
                "トーキョー",
            )
        });
    }
    let dict = builder.build().unwrap();
    for (fail_on_flush, kind) in [
        (false, ErrorKind::BrokenPipe),
        (true, ErrorKind::PermissionDenied),
    ] {
        let error =
            hasami::dict::write_lexicon_csv(&dict, FailingWriter { fail_on_flush }).unwrap_err();
        assert_eq!(error.kind(), kind);
    }
}

// ==========================================================================
// hasami merge・repair の CLI
// ==========================================================================

#[cfg(feature = "cli")]
mod cli_update_output {
    use super::*;
    use std::fs;
    use std::path::Path;

    fn prepare(dir: &Path) {
        for (name, word) in [("a.bak", "甲"), ("a.hsd", "乙")] {
            let mut builder = DictBuilder::new();
            builder.add_entry(entry_with_ids(word, 0, 0));
            write_hsd(&builder, &dir.join(name));
        }
        fs::write(
            dir.join("add.csv"),
            "丙,0,0,1,名詞,一般,*,*,*,*,丙,ヘイ,ヘイ\n",
        )
        .unwrap();
    }

    fn run(dir: &Path, args: &[&str]) -> String {
        let result = std::process::Command::new(env!("CARGO_BIN_EXE_hasami"))
            .current_dir(dir)
            .args(args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(result.status.success(), "{args:?}: {stderr}");
        stderr.into_owned()
    }

    fn check_updates(command: &str, add: &str) {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        prepare(dir);
        let input = dir.join("a.bak");
        let sibling = dir.join("a.hsd");
        let original = fs::read(&input).unwrap();
        let untouched = fs::read(&sibling).unwrap();
        let surfaces = |path: &Path| Dictionary::load(path).unwrap().surfaces().unwrap();

        // 明示した出力にだけ .hsd を補う。
        for output in ["other.hsd", "copy"] {
            run(dir, &[command, "-d", "a.bak", add, "add.csv", "-o", output]);
            assert_eq!(
                surfaces(&dir.join(output).with_extension("hsd")),
                ["丙", "甲"]
            );
            assert!(fs::read(&input).unwrap() == original);
            assert!(fs::read(&sibling).unwrap() == untouched);
        }

        run(dir, &[command, "-d", "a.bak", add, "add.csv"]);
        assert!(
            fs::read(&sibling).unwrap() == untouched,
            "{command} changed a.hsd"
        );
        assert_eq!(surfaces(&input), ["丙", "甲"]);

        run(dir, &[command, "-d", "a.hsd", add, "add.csv"]);
        assert_eq!(surfaces(&sibling), ["丙", "乙"]);
    }

    #[test]
    fn merge_updates_only_the_selected_dictionary() {
        check_updates("merge", "-i");
    }

    #[test]
    fn repair_updates_only_the_selected_dictionary() {
        check_updates("repair", "--merge");
    }

    #[test]
    fn repair_skips_rebuild_when_unchanged() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        prepare(dir);
        let input = fs::read(dir.join("a.bak")).unwrap();
        let sibling = fs::read(dir.join("a.hsd")).unwrap();
        let stderr = run(dir, &["repair", "-d", "a.bak"]);
        assert!(fs::read(dir.join("a.hsd")).unwrap() == sibling);
        assert!(fs::read(dir.join("a.bak")).unwrap() == input);
        assert!(stderr.contains("Skipping rebuild"), "{stderr}");
    }
}

/// `hasami repair` を実行し、書き出された辞書の (表層形, 読み) を返す
#[cfg(feature = "cli")]
fn run_cli_repair(name: &str, extra_args: &[&str]) -> Vec<(String, String)> {
    let mut builder = DictBuilder::new();
    builder.add_entry(entry("、", "記号,読点,*,*", "、", "、", "、"));
    builder.add_entry(entry("林", "名詞,固有名詞,人名,姓", "林", "リン", "リン"));
    builder.add_entry(entry(
        "林",
        "名詞,固有名詞,人名,姓",
        "林",
        "ハヤシ",
        "ハヤシ",
    ));
    let dir = std::env::temp_dir();
    let input = dir.join(format!("hasami_{}_{name}_in.hsd", std::process::id()));
    let output = dir.join(format!("hasami_{}_{name}_out.hsd", std::process::id()));
    write_hsd(&builder, &input);
    let list = write_temp(&format!("{name}.csv"), "林,リン,\"名詞,固有名詞,人名\"\n");

    let result = std::process::Command::new(env!("CARGO_BIN_EXE_hasami"))
        .arg("repair")
        .arg("--dict")
        .arg(&input)
        .arg("--output")
        .arg(&output)
        .arg("--remove")
        .arg(&list)
        .args(extra_args)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "hasami repair failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );

    let repaired = Dictionary::load(&output).unwrap();
    let mut entries = Vec::new();
    repaired
        .for_each_entry(|e| {
            entries.push((e.surface.to_string(), e.reading.to_string()));
            Ok(())
        })
        .unwrap();
    for path in [&input, &output, &list] {
        let _ = std::fs::remove_file(path);
    }
    entries
}

/// `--no-pronunciation-repair` は削除リストだけを適用し、記号の読みを変えない
#[cfg(feature = "cli")]
#[test]
fn test_cli_repair_without_pronunciation_repair_keeps_symbol_readings() {
    let entries = run_cli_repair("cli_repair_keep", &["--no-pronunciation-repair"]);
    assert!(entries.contains(&("、".into(), "、".into())), "{entries:?}");
    assert!(
        entries.contains(&("林".into(), "ハヤシ".into())),
        "{entries:?}"
    );
    assert!(
        !entries.contains(&("林".into(), "リン".into())),
        "{entries:?}"
    );
}

/// 既定では発音の修復が走るが、記号の読み (記号そのもの) は空にしない
#[cfg(feature = "cli")]
#[test]
fn test_cli_repair_keeps_symbol_readings_by_default() {
    let entries = run_cli_repair("cli_repair_default", &[]);
    assert!(entries.contains(&("、".into(), "、".into())), "{entries:?}");
    assert!(
        !entries.contains(&("林".into(), "リン".into())),
        "{entries:?}"
    );
}

/// 読みも発音もカタカナでない記号以外の語 (ラテン文字の読み) は、発音の修復で読みを空にして
/// 解析時の綴り読みに任せる
#[test]
fn test_repair_pronunciation_clears_latin_readings_but_keeps_symbols() {
    let mut builder = DictBuilder::new();
    builder.add_entry(entry("、", "記号,読点,*,*", "、", "、", "、"));
    builder.add_entry(entry(
        "Siemens",
        "名詞,固有名詞,組織,*",
        "Siemens",
        "siemens",
        "siemens",
    ));
    assert_eq!(builder.repair_pronunciation(), 1);
    let readings: Vec<(&str, &str)> = builder
        .entries()
        .iter()
        .map(|e| (&*e.surface, &*e.reading))
        .collect();
    assert_eq!(readings, vec![("、", "、"), ("Siemens", "")]);
}

/// matrix.def なしで作った辞書（使われている ID を覆うゼロ行列）を読み込んでも、文脈 ID の
/// 検査で全エントリが範囲外にならず、`drop_invalid_context_ids` も何も消さない
#[test]
fn test_load_hsd_without_matrix_keeps_all_entries() {
    let mut builder = DictBuilder::new();
    builder.add_entry(entry("猫", "名詞,一般,*,*", "猫", "ネコ", "ネコ"));
    builder.add_entry(entry("犬", "名詞,一般,*,*", "犬", "イヌ", "イヌ"));
    let hsd = std::env::temp_dir().join(format!("hasami_{}_no_matrix.hsd", std::process::id()));
    write_hsd(&builder, &hsd);

    let mut loaded = DictBuilder::new();
    loaded.load_hsd(&hsd).unwrap();
    assert!(loaded.check_context_ids().is_ok());
    assert_eq!(loaded.drop_invalid_context_ids(), 0);
    assert_eq!(loaded.entry_count(), 2);

    let _ = std::fs::remove_file(&hsd);
}

/// MeCab 形式 CSV の `#` で始まる行は、エントリの列数に満たなければコメントとして読み飛ばす。
/// `#` で始まるハッシュタグの語 (13 列そろった行) は読み込む
#[test]
fn test_add_csv_skips_comment_lines_but_keeps_hashtag_entries() {
    let csv = write_temp(
        "add_csv_comments.csv",
        "# 「MySQL」の読みを足す\n\
         MySQL,1288,1288,-9000,名詞,固有名詞,一般,*,*,*,MySQL,マイエスキューエル,マイエスキューエル\n\
         \n\
         #タグ,1288,1288,3942,名詞,固有名詞,一般,*,*,*,#タグ,タグ,タグ\n",
    );
    let mut builder = DictBuilder::new();
    builder.add_csv(&csv).unwrap();
    let surfaces: Vec<&str> = builder.entries().iter().map(|e| &*e.surface).collect();
    assert_eq!(surfaces, vec!["MySQL", "#タグ"]);
    let _ = std::fs::remove_file(&csv);
}

/// CSV のエラーは空行を含めた実際の行番号で報告する
#[test]
fn test_add_csv_reports_physical_line_number() {
    let csv = write_temp(
        "add_csv_line_no.csv",
        "猫,1,1,3000,名詞,一般,*,*,*,*,猫,ネコ,ネコ\n\n\n犬,1,1\n",
    );
    let mut builder = DictBuilder::new();
    let err = builder.add_csv(&csv).unwrap_err().to_string();
    assert!(err.contains(":4: too few columns"), "{err}");
    let _ = std::fs::remove_file(&csv);
}

/// 辞書 CSV と unk.def のエラーには、空行や引用内の改行も数えたレコードの開始行を出す。
#[test]
fn test_csv_and_unk_report_physical_line_numbers() {
    for newline in ["\n", "\r\n", "\r"] {
        for (prefix, line_no) in [
            ("DEFAULT,0,0,99,名詞\n", 2),
            ("DEFAULT,0,0,99,名詞\n\n\n", 4),
            ("\u{feff}\n\n", 3),
            ("\u{feff}DEFAULT,0,0,99,\"名詞\n一般\"\n\n", 4),
        ] {
            let input = format!("{prefix}ALPHA,Z,0,99,\"名詞\n一般\"").replace('\n', newline);
            for name in ["line_number.csv", "line_number_unk.def"] {
                let path = write_temp(name, &input);
                let mut builder = DictBuilder::new();
                let result = if name.ends_with(".csv") {
                    builder.add_csv(&path)
                } else {
                    builder.load_unk(&path)
                };
                let _ = std::fs::remove_file(&path);
                let error = result.unwrap_err().to_string();
                let expected = format!("{}:{line_no}: invalid left_id `Z`", path.display());
                assert!(error.starts_with(&expected), "{input:?}: {error}");
            }
        }
    }
}

// ==========================================================================
// 一般語の固有名詞の降格（repair --demote-common-proper-nouns）
// ==========================================================================

/// 降格の判定に使う参照辞書（IPAdic 単体の代わり）。語基と接尾辞を持つ。
/// 降格先の品詞の文脈 ID は、その品詞のエントリが最も多く使う組になる
/// （名詞,一般 は (10, 10) が 5 語、(13, 13) が 1 語）
fn demotion_reference_builder() -> DictBuilder {
    let mut builder = DictBuilder::new();
    let words: [(&str, u16, i16, &str, &str); 16] = [
        ("成果", 10, 3000, "名詞,一般,*,*", "セイカ"),
        ("可視", 10, 3000, "名詞,一般,*,*", "カシ"),
        ("多角", 10, 3000, "名詞,一般,*,*", "タカク"),
        ("中央", 10, 3000, "名詞,一般,*,*", "チュウオウ"),
        ("こだま", 10, 3000, "名詞,一般,*,*", "コダマ"),
        ("心理", 13, 3000, "名詞,一般,*,*", "シンリ"),
        ("担当", 11, 3000, "名詞,サ変接続,*,*", "タントウ"),
        ("安全", 12, 3000, "名詞,形容動詞語幹,*,*", "アンゼン"),
        ("物", 20, 4000, "名詞,接尾,一般,*", "ブツ"),
        ("者", 20, 4000, "名詞,接尾,一般,*", "シャ"),
        ("性", 20, 4000, "名詞,接尾,一般,*", "セイ"),
        ("線", 20, 4000, "名詞,接尾,一般,*", "セン"),
        ("学", 20, 4000, "名詞,接尾,一般,*", "ガク"),
        // 人名の読みは接尾辞の読みに数えない（コストが高いので解析では選ばれない）
        ("学", 30, 9000, "名詞,固有名詞,人名,名", "マナブ"),
        ("化", 21, 4000, "名詞,接尾,サ変接続,*", "カ"),
        ("的", 22, 4000, "名詞,接尾,形容動詞語幹,*", "テキ"),
    ];
    for (surface, id, cost, pos, reading) in words {
        builder.add_entry(DictEntry {
            left_id: id,
            right_id: id,
            cost,
            ..entry(surface, pos, surface, reading, reading)
        });
    }
    builder
}

/// 降格の対象になりうる「名詞,固有名詞,一般」の語と、対象外の品詞の語を持つビルダー
fn demotion_target_builder() -> DictBuilder {
    let mut builder = DictBuilder::new();
    let words = [
        ("成果物", "セイカブツ"),
        ("可視化", "カシカ"),
        ("多角的", "タカクテキ"),
        ("担当者", "タントウシャ"),
        ("心理的安全性", "シンリテキアンゼンセイ"),
        // 「〜線」は路線名を作る接尾辞なので許可リストに無い
        ("中央線", "チュウオウセン"),
        // 接尾辞を字どおりに読まない（人名）
        ("こだま学", "コダママナブ"),
        // 途中の「的」の後に語基が無い
        ("安全的性", "アンゼンテキセイ"),
        // 参照辞書で未知語を含む
        ("ABC化", "エービーシーカ"),
    ];
    for (surface, reading) in words {
        builder.add_entry(DictEntry {
            left_id: 40,
            right_id: 40,
            cost: 2500,
            ..entry(surface, "名詞,固有名詞,一般,*", surface, reading, reading)
        });
    }
    // 人名・地域・組織は対象外
    builder.add_entry(DictEntry {
        left_id: 41,
        right_id: 41,
        ..entry(
            "成果物",
            "名詞,固有名詞,人名,一般",
            "成果物",
            "セイカブツ",
            "セイカブツ",
        )
    });
    builder
}

/// 表層形 → (品詞, 左文脈 ID, 右文脈 ID, コスト, 読み)
fn entries_by_surface(builder: &DictBuilder) -> Vec<(String, String, u16, u16, i16, String)> {
    builder
        .entries()
        .iter()
        .map(|e| {
            (
                e.surface.to_string(),
                e.pos.to_string(),
                e.left_id,
                e.right_id,
                e.cost,
                e.reading.to_string(),
            )
        })
        .collect()
}

#[test]
fn test_demote_common_proper_nouns_by_reference_analysis() {
    let reference = std::sync::Arc::new(demotion_reference_builder().build().unwrap());
    let mut builder = demotion_target_builder();

    let stats = builder.demote_common_proper_nouns(&reference).unwrap();

    let entries = entries_by_surface(&builder);
    let find = |surface: &str, pos_prefix: &str| {
        entries
            .iter()
            .find(|e| e.0 == surface && e.1.starts_with(pos_prefix))
            .unwrap_or_else(|| panic!("{surface} [{pos_prefix}] not found: {entries:?}"))
            .clone()
    };
    // 語末の接尾辞で降格先が決まり、文脈 ID はその品詞で最も多い組になる。コストと読みは変えない
    let expected = [
        ("成果物", "名詞,一般,*,*", 10, "セイカブツ"),
        ("担当者", "名詞,一般,*,*", 10, "タントウシャ"),
        (
            "心理的安全性",
            "名詞,一般,*,*",
            10,
            "シンリテキアンゼンセイ",
        ),
        ("可視化", "名詞,サ変接続,*,*", 11, "カシカ"),
        ("多角的", "名詞,形容動詞語幹,*,*", 12, "タカクテキ"),
    ];
    for (surface, pos, id, reading) in expected {
        assert_eq!(
            find(surface, pos),
            (
                surface.to_string(),
                pos.to_string(),
                id,
                id,
                2500,
                reading.to_string()
            )
        );
    }
    for surface in ["中央線", "こだま学", "安全的性", "ABC化"] {
        assert_eq!(find(surface, "名詞,固有名詞,一般").2, 40, "{surface}");
    }
    assert_eq!(find("成果物", "名詞,固有名詞,人名").2, 41);

    assert_eq!(stats.examined, 9);
    assert_eq!(stats.demoted, 5);
    let by_pos: Vec<(&str, u16, u16, usize)> = stats
        .by_pos
        .iter()
        .map(|p| (p.pos.as_str(), p.left_id, p.right_id, p.entries))
        .collect();
    assert_eq!(
        by_pos,
        vec![
            ("名詞,一般,*,*", 10, 10, 3),
            ("名詞,サ変接続,*,*", 11, 11, 1),
            ("名詞,形容動詞語幹,*,*", 12, 12, 1),
        ]
    );
    assert_eq!(
        stats.by_suffix,
        vec![
            ("化".to_string(), 1),
            ("性".to_string(), 1),
            ("物".to_string(), 1),
            ("的".to_string(), 1),
            ("者".to_string(), 1),
        ]
    );
    assert_eq!(stats.samples.len(), 5);
}

/// 参照辞書の文脈 ID を持ち込むので、接続行列が違う参照辞書はエラーにする
#[test]
fn test_demote_common_proper_nouns_requires_same_matrix() {
    let matrix = hasami::dict::ConnectionMatrix::zeros(50, 50);
    let mut reference = demotion_reference_builder();
    reference.set_matrix(matrix.clone());
    let reference = std::sync::Arc::new(reference.build().unwrap());

    let mut same = demotion_target_builder();
    same.set_matrix(matrix.clone());
    assert_eq!(
        same.demote_common_proper_nouns(&reference).unwrap().demoted,
        5
    );

    let mut other = matrix;
    other.costs[0] = 1;
    let mut different = demotion_target_builder();
    different.set_matrix(other);
    let err = different
        .demote_common_proper_nouns(&reference)
        .unwrap_err()
        .to_string();
    assert!(err.contains("different connection matrix"), "{err}");
    // エラーのときは何も変えない
    assert!(
        different
            .entries()
            .iter()
            .all(|e| e.pos.starts_with("名詞,固有名詞"))
    );
}

/// 参照辞書に降格先の品詞のエントリが無ければ、文脈 ID を決められないのでエラーにする
#[test]
fn test_demote_common_proper_nouns_requires_target_pos_in_reference() {
    let mut reference = DictBuilder::new();
    reference.add_entry(entry("成果", "名詞,一般,*,*", "成果", "セイカ", "セイカ"));
    reference.add_entry(entry("物", "名詞,接尾,一般,*", "物", "ブツ", "ブツ"));
    let reference = std::sync::Arc::new(reference.build().unwrap());
    let mut builder = demotion_target_builder();

    let err = builder
        .demote_common_proper_nouns(&reference)
        .unwrap_err()
        .to_string();
    assert!(err.contains("名詞,サ変接続"), "{err}");
}

/// `hasami repair --demote-common-proper-nouns` は降格してメタデータの repairs に操作を残す
#[cfg(feature = "cli")]
#[test]
fn test_cli_repair_demote_common_proper_nouns() {
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let input = dir.join(format!("hasami_{pid}_demote_in.hsd"));
    let reference = dir.join(format!("hasami_{pid}_demote_ref.hsd"));
    let output = dir.join(format!("hasami_{pid}_demote_out.hsd"));
    write_hsd(&demotion_target_builder(), &input);
    write_hsd(&demotion_reference_builder(), &reference);

    let result = std::process::Command::new(env!("CARGO_BIN_EXE_hasami"))
        .arg("repair")
        .arg("--dict")
        .arg(&input)
        .arg("--output")
        .arg(&output)
        .arg("--no-pronunciation-repair")
        .arg("--demote-common-proper-nouns")
        .arg(&reference)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(result.status.success(), "hasami repair failed: {stderr}");
    assert!(stderr.contains("Demoted 5 of 9"), "{stderr}");

    let repaired = Dictionary::load(&output).unwrap();
    assert!(
        repaired
            .meta()
            .get(hasami::hsd::meta::KEY_REPAIRS)
            .is_some_and(|ops| ops.split(',').any(|op| op == "demote-common-proper-nouns")),
        "{:?}",
        repaired.meta().get(hasami::hsd::meta::KEY_REPAIRS)
    );
    let mut pos_of = Vec::new();
    repaired
        .for_each_entry(|e| {
            pos_of.push((e.surface.to_string(), e.pos.to_string()));
            Ok(())
        })
        .unwrap();
    assert!(
        pos_of.contains(&("可視化".into(), "名詞,サ変接続,*,*".into())),
        "{pos_of:?}"
    );
    assert!(
        pos_of.contains(&("中央線".into(), "名詞,固有名詞,一般,*".into())),
        "{pos_of:?}"
    );
    for path in [&input, &reference, &output] {
        let _ = std::fs::remove_file(path);
    }
}

// ==========================================================================
// 文や句を 1 語にした名詞の削除（repair --drop-sentence-like-nouns）
// ==========================================================================

/// 活用型・活用形付きのエントリ（活用しない語は `*`）
fn conj_entry(
    surface: &str,
    pos: &str,
    conj: (&str, &str),
    base_form: &str,
    reading: &str,
    cost: i16,
) -> DictEntry {
    DictEntry {
        cost,
        conj_type: conj.0.into(),
        conj_form: conj.1.into(),
        ..entry(surface, pos, base_form, reading, reading)
    }
}

/// 削除の判定に使う参照辞書（IPAdic 単体の代わり）。接続行列は無く、語のコストの和で分割が決まる
fn sentence_reference_builder() -> DictBuilder {
    const NONE: (&str, &str) = ("*", "*");
    let mut builder = DictBuilder::new();
    let words = [
        conj_entry(
            "し",
            "動詞,自立,*,*",
            ("サ変・スル", "連用形"),
            "する",
            "シ",
            100,
        ),
        conj_entry(
            "ませ",
            "助動詞,*,*,*",
            ("特殊・マス", "未然形"),
            "ます",
            "マセ",
            100,
        ),
        conj_entry(
            "ん",
            "助動詞,*,*,*",
            ("不変化型", "基本形"),
            "ん",
            "ン",
            100,
        ),
        conj_entry("い", "動詞,自立,*,*", ("一段", "未然形"), "いる", "イ", 100),
        conj_entry(
            "ない",
            "助動詞,*,*,*",
            ("特殊・ナイ", "基本形"),
            "ない",
            "ナイ",
            100,
        ),
        conj_entry("どう", "副詞,助詞類接続,*,*", NONE, "どう", "ドウ", 100),
        conj_entry(
            "でしょ",
            "助動詞,*,*,*",
            ("特殊・デス", "未然形"),
            "です",
            "デショ",
            100,
        ),
        conj_entry(
            "う",
            "助動詞,*,*,*",
            ("不変化型", "基本形"),
            "う",
            "ウ",
            100,
        ),
        conj_entry("好き", "名詞,形容動詞語幹,*,*", NONE, "好き", "スキ", 100),
        conj_entry("君", "名詞,代名詞,一般,*", NONE, "君", "キミ", 100),
        conj_entry("が", "助詞,格助詞,一般,*", NONE, "が", "ガ", 100),
        conj_entry(
            "だ",
            "助動詞,*,*,*",
            ("特殊・ダ", "基本形"),
            "だ",
            "ダ",
            100,
        ),
        conj_entry("。", "記号,句点,*,*", NONE, "。", "。", 100),
        conj_entry("…", "記号,一般,*,*", NONE, "…", "…", 100),
        conj_entry(
            "モーニング",
            "名詞,一般,*,*",
            NONE,
            "モーニング",
            "モーニング",
            100,
        ),
        conj_entry("娘", "名詞,一般,*,*", NONE, "娘", "ムスメ", 100),
        conj_entry("ひな", "名詞,一般,*,*", NONE, "ひな", "ヒナ", 100),
        conj_entry(
            "た",
            "助動詞,*,*,*",
            ("特殊・タ", "基本形"),
            "た",
            "タ",
            100,
        ),
        conj_entry("一緒", "名詞,サ変接続,*,*", NONE, "一緒", "イッショ", 100),
        conj_entry("に", "助詞,格助詞,一般,*", NONE, "に", "ニ", 100),
        conj_entry("も", "助詞,係助詞,*,*", NONE, "も", "モ", 100),
        // 参照辞書自身の名詞。単独でも い/ない の方が安いが、参照辞書の語は削除しない
        conj_entry("いない", "名詞,一般,*,*", NONE, "いない", "イナイ", 5000),
        // 参照辞書の小数点（文末記号だけの名詞。読みは比べない）
        conj_entry("．", "名詞,数,*,*", NONE, "．", "．", 100),
    ];
    for w in words {
        builder.add_entry(w);
    }
    builder
}

/// 削除の対象になりうる名詞と、残すべき名詞を持つビルダー
fn sentence_target_builder() -> DictBuilder {
    let mut builder = DictBuilder::new();
    let words = [
        // 述語で終わる文
        (
            "どうでしょう",
            "名詞,固有名詞,一般,*",
            "どうでしょう",
            "ドウデショウ",
        ),
        ("いない", "名詞,固有名詞,組織,*", "いない", "イナイ"),
        ("好きだ。", "名詞,固有名詞,一般,*", "好きだ。", "スキダ"),
        // 表記ゆれ（原形が漢字語）
        ("しません", "名詞,固有名詞,一般,*", "志摩線", "シマセン"),
        // 助詞で終わる句・機能語だけの並び（人名でも削除する）
        ("一緒に", "名詞,固有名詞,一般,*", "一緒に", "イッショニ"),
        ("にも", "名詞,固有名詞,人名,一般", "にも", "ニモ"),
        // 記号 + 文末記号
        ("…。", "名詞,固有名詞,人名,一般", "…。", "サイレンス"),
        // 残す: 文末記号が名前の一部、内容語が 2 つ以上の文 + 文末記号（作品名）、名詞 + た（名前のでたらめな分割）、
        // 参照辞書自身の語
        (
            "モーニング娘。",
            "名詞,固有名詞,一般,*",
            "モーニング娘。",
            "モーニングムスメ",
        ),
        (
            "君が好きだ。",
            "名詞,固有名詞,一般,*",
            "君が好きだ。",
            "キミガスキダ",
        ),
        ("ひなた", "名詞,固有名詞,一般,*", "ひなた", "ヒナタ"),
        ("いない", "名詞,一般,*,*", "いない", "イナイ"),
        // 参照辞書の語は、発音の修復で読みが空になっていても残す
        ("．", "名詞,数,*,*", "．", ""),
        // 名詞以外は判定しない
        ("しません", "感動詞,*,*,*", "しません", "シマセン"),
    ];
    for (surface, pos, base, reading) in words {
        builder.add_entry(entry(surface, pos, base, reading, reading));
    }
    builder
}

#[test]
fn test_drop_sentence_like_nouns_by_reference_analysis() {
    use hasami::dict::SentenceLikeReason;
    let reference = std::sync::Arc::new(sentence_reference_builder().build().unwrap());
    let mut builder = sentence_target_builder();

    let stats = builder.drop_sentence_like_nouns(&reference).unwrap();

    let mut kept: Vec<(String, String)> = builder
        .entries()
        .iter()
        .map(|e| (e.surface.to_string(), e.pos.to_string()))
        .collect();
    kept.sort();
    let mut expected: Vec<(String, String)> = [
        ("．", "名詞,数,*,*"),
        ("いない", "名詞,一般,*,*"),
        ("しません", "感動詞,*,*,*"),
        ("ひなた", "名詞,固有名詞,一般,*"),
        ("モーニング娘。", "名詞,固有名詞,一般,*"),
        ("君が好きだ。", "名詞,固有名詞,一般,*"),
    ]
    .iter()
    .map(|(s, p)| (s.to_string(), p.to_string()))
    .collect();
    expected.sort();
    assert_eq!(kept, expected, "{stats:?}");

    // 名詞で、表層形にひらがなか文末記号を含むもの
    assert_eq!(stats.examined, 12);
    assert_eq!(stats.dropped, 7);
    let count = |reason: SentenceLikeReason| {
        stats
            .by_reason
            .iter()
            .find(|(r, _)| *r == reason)
            .map_or(0, |(_, n)| *n)
    };
    assert_eq!(count(SentenceLikeReason::Predicate), 4, "{stats:?}");
    assert_eq!(count(SentenceLikeReason::NounParticle), 1, "{stats:?}");
    assert_eq!(count(SentenceLikeReason::FunctionWords), 1, "{stats:?}");
    assert_eq!(count(SentenceLikeReason::SymbolsWithEnder), 1, "{stats:?}");
    assert_eq!(stats.by_reason.len(), SentenceLikeReason::ALL.len());
    // 例は理由ごとに 3 件まで（述語で終わる文は 4 件中 3 件）
    assert_eq!(stats.samples.len(), 6);
}

/// `hasami repair --drop-sentence-like-nouns` は削除してメタデータの repairs に操作を残す。
/// 参照辞書を `--demote-common-proper-nouns` と共有しても動く
#[cfg(feature = "cli")]
#[test]
fn test_cli_repair_drop_sentence_like_nouns() {
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let input = dir.join(format!("hasami_{pid}_sentence_in.hsd"));
    let reference = dir.join(format!("hasami_{pid}_sentence_ref.hsd"));
    let output = dir.join(format!("hasami_{pid}_sentence_out.hsd"));
    write_hsd(&sentence_target_builder(), &input);
    write_hsd(&sentence_reference_builder(), &reference);

    let result = std::process::Command::new(env!("CARGO_BIN_EXE_hasami"))
        .arg("repair")
        .arg("--dict")
        .arg(&input)
        .arg("--output")
        .arg(&output)
        .arg("--no-pronunciation-repair")
        .arg("--drop-sentence-like-nouns")
        .arg(&reference)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(result.status.success(), "hasami repair failed: {stderr}");
    assert!(stderr.contains("Dropped 7 of 12 noun entries"), "{stderr}");
    assert!(stderr.contains("predicate:4"), "{stderr}");

    let repaired = Dictionary::load(&output).unwrap();
    assert!(
        repaired
            .meta()
            .get(hasami::hsd::meta::KEY_REPAIRS)
            .is_some_and(|ops| ops.split(',').any(|op| op == "drop-sentence-like-nouns")),
        "{:?}",
        repaired.meta().get(hasami::hsd::meta::KEY_REPAIRS)
    );
    assert_eq!(repaired.entry_count(), 6);
    for path in [&input, &reference, &output] {
        let _ = std::fs::remove_file(path);
    }
}

/// 数と単位の組の判定に使う参照辞書（数は既知語で持つ）
fn quantity_reference_builder() -> DictBuilder {
    const NONE: (&str, &str) = ("*", "*");
    let mut builder = DictBuilder::new();
    for (surface, pos, reading) in [
        ("50", "名詞,数,*,*", "ゴジュウ"),
        ("30", "名詞,数,*,*", "サンジュウ"),
        ("0", "名詞,数,*,*", "ゼロ"),
        ("1", "名詞,数,*,*", "イチ"),
        (".", "名詞,数,*,*", "テン"),
        ("%", "名詞,接尾,助数詞,*", "パーセント"),
        ("℃", "名詞,接尾,助数詞,*", "ド"),
        ("‰", "記号,一般,*,*", "‰"),
    ] {
        builder.add_entry(conj_entry(surface, pos, NONE, surface, reading, 100));
    }
    builder
}

/// 数と単位の組の固有名詞と、残すべき語を持つビルダー
fn quantity_target_builder() -> DictBuilder {
    let mut builder = DictBuilder::new();
    for (surface, pos, base, reading) in [
        ("50%", "名詞,固有名詞,一般,*", "50%", "ゴジュウパーセント"),
        ("0.1℃", "名詞,固有名詞,一般,*", "0.1℃", "レイテンイチドシー"),
        ("30℃", "名詞,固有名詞,一般,*", "30度", "サンジュウドシー"),
        // 残す: 組織の名前、参照辞書が単位を接尾辞にしない字、単位で終わらない語、固有名詞でない語
        ("30℃", "名詞,固有名詞,組織,*", "30℃", "サンジュウドシー"),
        ("50‰", "名詞,固有名詞,一般,*", "50‰", "ゴジュウパーミル"),
        (
            "50%ORANGE",
            "名詞,固有名詞,一般,*",
            "50%ORANGE",
            "ゴジュウパーセントオレンジ",
        ),
        ("50%", "名詞,一般,*,*", "50%", "ゴジュウパーセント"),
    ] {
        builder.add_entry(entry(surface, pos, base, reading, reading));
    }
    builder
}

#[test]
fn test_drop_quantity_nouns_by_reference_analysis() {
    let reference = std::sync::Arc::new(quantity_reference_builder().build().unwrap());
    let mut builder = quantity_target_builder();

    let stats = builder.drop_quantity_nouns(&reference).unwrap();

    let kept: Vec<(String, String)> = builder
        .entries()
        .iter()
        .map(|e| (e.surface.to_string(), e.pos.to_string()))
        .collect();
    assert_eq!(
        kept,
        vec![
            ("30℃".to_string(), "名詞,固有名詞,組織,*".to_string()),
            ("50‰".to_string(), "名詞,固有名詞,一般,*".to_string()),
            ("50%ORANGE".to_string(), "名詞,固有名詞,一般,*".to_string()),
            ("50%".to_string(), "名詞,一般,*,*".to_string()),
        ],
        "{stats:?}"
    );
    // 「名詞,固有名詞,一般」で表層形が数と単位の記号だけの語（50% 0.1℃ 30℃ 50‰）
    assert_eq!(stats.examined, 4);
    assert_eq!(stats.dropped, 3);
    assert_eq!(stats.samples.len(), 3);
}

/// `hasami repair --drop-quantity-nouns` は削除してメタデータの repairs に操作を残す
#[cfg(feature = "cli")]
#[test]
fn test_cli_repair_drop_quantity_nouns() {
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let input = dir.join(format!("hasami_{pid}_quantity_in.hsd"));
    let reference = dir.join(format!("hasami_{pid}_quantity_ref.hsd"));
    let output = dir.join(format!("hasami_{pid}_quantity_out.hsd"));
    write_hsd(&quantity_target_builder(), &input);
    write_hsd(&quantity_reference_builder(), &reference);

    let result = std::process::Command::new(env!("CARGO_BIN_EXE_hasami"))
        .arg("repair")
        .arg("--dict")
        .arg(&input)
        .arg("--output")
        .arg(&output)
        .arg("--no-pronunciation-repair")
        .arg("--drop-quantity-nouns")
        .arg(&reference)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(result.status.success(), "hasami repair failed: {stderr}");
    assert!(
        stderr.contains("Dropped 3 of 4 number-and-unit"),
        "{stderr}"
    );

    let repaired = Dictionary::load(&output).unwrap();
    assert!(
        repaired
            .meta()
            .get(hasami::hsd::meta::KEY_REPAIRS)
            .is_some_and(|ops| ops.split(',').any(|op| op == "drop-quantity-nouns")),
        "{:?}",
        repaired.meta().get(hasami::hsd::meta::KEY_REPAIRS)
    );
    assert_eq!(repaired.entry_count(), 4);
    for path in [&input, &reference, &output] {
        let _ = std::fs::remove_file(path);
    }
}

// ==========================================================================
// 配布辞書の受け入れ（noslop からの要望 H7・H8）
// ==========================================================================

/// 配布辞書を読み込む。`dict/` の配布辞書はリポジトリに置かない（`make dict` で作るか
/// `make dict-download` で取る）。環境変数 `HASAMI_TEST_DICT_DIR` を付けると、そのディレクトリの
/// 辞書を使う（`scripts/build-dict.sh --out DIR` で作り直した辞書を試す）
fn load_distributed_dict(name: &str) -> Analyzer {
    let dir = std::env::var("HASAMI_TEST_DICT_DIR")
        .unwrap_or_else(|_| format!("{}/dict", env!("CARGO_MANIFEST_DIR")));
    let path = format!("{dir}/{name}.hsd");
    Analyzer::load(&path).unwrap_or_else(|e| {
        panic!("{path}: {e}（`make dict` で作るか、`make dict-download` で取ったか確認）")
    })
}

/// (表層形, 品詞の先頭 2 要素, 原形) の列
fn surface_pos_base(analyzer: &mut Analyzer, text: &str) -> Vec<(String, String, String)> {
    analyzer
        .tokenize(text)
        .iter()
        .map(|t| {
            let pos: Vec<&str> = t.pos.split(',').take(2).collect();
            (
                t.surface.to_string(),
                pos.join(","),
                t.base_form.to_string(),
            )
        })
        .collect()
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored で実行"]
fn test_distributed_dicts_common_words_are_not_proper_nouns() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        // 1 語で、固有名詞でない品詞になる
        let words = [
            ("成果物", "名詞,一般"),
            ("担当者", "名詞,一般"),
            ("安全性", "名詞,一般"),
            ("多角的", "名詞,形容動詞語幹"),
            ("包括的", "名詞,形容動詞語幹"),
            ("心理的", "名詞,形容動詞語幹"),
            ("可視化", "名詞,サ変接続"),
            ("言語化", "名詞,サ変接続"),
            ("ステークホルダー", "名詞,一般"),
            ("エンゲージメント", "名詞,一般"),
            ("ユースケース", "名詞,一般"),
            ("爆速", "名詞,形容動詞語幹"),
            ("深掘り", "名詞,サ変接続"),
            ("腹落ち", "名詞,サ変接続"),
        ];
        for (word, pos) in words {
            let tokens = surface_pos_base(&mut analyzer, &format!("{word}を"));
            assert_eq!(
                tokens[0],
                (word.to_string(), pos.to_string(), word.to_string()),
                "{name}: {tokens:?}"
            );
        }
        // 表記ゆれの「深堀り」は原形を「深掘り」にそろえる
        let tokens = surface_pos_base(&mut analyzer, "深堀りしていきます");
        assert_eq!(
            tokens[0],
            (
                "深堀り".to_string(),
                "名詞,サ変接続".to_string(),
                "深掘り".to_string()
            ),
            "{name}: {tokens:?}"
        );
        // 「心理的安全性」は 2 語とも一般名詞
        let tokens = surface_pos_base(&mut analyzer, "心理的安全性を高める");
        assert!(
            tokens[..2].iter().all(|t| !t.1.contains("固有名詞")),
            "{name}: {tokens:?}"
        );
        // 否定の「ない」を 1 語の形容詞「できない」に埋もれさせない
        let surfaces: Vec<String> = surface_pos_base(&mut analyzer, "できないわけではない")
            .into_iter()
            .map(|t| t.0)
            .collect();
        assert_eq!(
            surfaces,
            vec!["でき", "ない", "わけ", "で", "は", "ない"],
            "{name}"
        );
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored で実行"]
fn test_distributed_dicts_verb_base_forms() {
    for name in ["ipadic", "ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (text, surface, base) in [
            ("前提が誤っていた", "誤っ", "誤る"),
            ("ことを示している", "示し", "示す"),
            ("設定を読み込み、", "読み込み", "読み込む"),
        ] {
            let tokens = surface_pos_base(&mut analyzer, text);
            assert!(
                tokens
                    .iter()
                    .any(|t| t.0 == surface && t.1.starts_with("動詞") && t.2 == base),
                "{name}: {text}: {tokens:?}"
            );
        }
    }
}

/// NEologd を含む辞書でも、文や句・句点付きの語・かな書きの表記ゆれ（Issue #1〜#3）が 1 語にならず、
/// IPAdic 単体と同じ語の切り方になる。数と単位の記号も分かれる
#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored で実行"]
fn test_distributed_dicts_split_sentence_like_nouns_like_ipadic() {
    const INPUTS: [&str; 16] = [
        "どうでしょう。",
        "新しい道具を作りました。",
        "今後ともよろしくお願いします。",
        "これは個人の感想です。",
        "一人でできるかな。",
        "ノイズならスルーする。",
        "そんなことはしません",
        "まだ誰もいない",
        "話の辻褄を合わせる",
        "「そんな必要はありません」",
        "私はこの歌が好きだ。",
        "こんにちは。",
        "考えたり……。",
        "転校生が学園にやってきた。",
        "「それはどうかしら?」",
        "「今度は自分が回ろう」",
    ];
    let surfaces = |analyzer: &mut Analyzer, text: &str| -> Vec<String> {
        surface_pos_base(analyzer, text)
            .into_iter()
            .map(|t| t.0)
            .collect()
    };
    let mut ipadic = load_distributed_dict("ipadic");
    let expected: Vec<Vec<String>> = INPUTS.iter().map(|t| surfaces(&mut ipadic, t)).collect();
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (text, want) in INPUTS.iter().zip(&expected) {
            assert_eq!(&surfaces(&mut analyzer, text), want, "{name}: {text}");
        }
        // 文末記号・区切りの記号が名前の一部の語と、内容語が 2 つ以上の文 + 文末記号の作品名は 1 語のまま
        for word in [
            "モーニング娘。",
            "Yahoo!ニュース",
            "やはり俺の青春ラブコメはまちがっている。",
        ] {
            let tokens = surfaces(&mut analyzer, &format!("{word}が好きだ"));
            assert_eq!(tokens[0], word, "{name}: {tokens:?}");
        }
        // 数と単位の記号は分かれ、単位は 名詞,接尾,助数詞 になる
        for (text, unit) in [("50%増えた", "%"), ("30℃の日", "℃"), ("5㎞走る", "㎞")] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens
                    .iter()
                    .any(|t| &*t.surface == unit && t.pos.starts_with("名詞,接尾,助数詞")),
                "{name}: {text}: {tokens:?}"
            );
        }
    }
}

// ==========================================================================
// CLI（hasami tokenize の標準入力）
// ==========================================================================

/// サンプル監査で見つけた衝突を、本文を転載しない短い文で再現する。
#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_sample_corpus_grammar_and_readings() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (text, surface, pos, reading) in [
            ("二わり減った。", "わり", "名詞,接尾,助数詞", "ワリ"),
            ("一ねん待つ。", "ねん", "名詞,接尾,助数詞", "ネン"),
            ("三けん確認する。", "けん", "名詞,接尾,助数詞", "ケン"),
            ("十ぷん待つ。", "ぷん", "名詞,接尾,助数詞", "プン"),
            ("ふつか休む。", "ふつか", "名詞,副詞可能", "フツカ"),
            (
                "典型的ないちにちだ。",
                "いちにち",
                "名詞,副詞可能",
                "イチニチ",
            ),
            ("とはいえ変更する。", "とはいえ", "接続詞", "トハイエ"),
            ("おもしろそうだ。", "おもしろ", "形容詞", "オモシロ"),
            ("R&Dを進める。", "R&D", "名詞,一般", "アールアンドディー"),
            (
                "オンコールの当番だ。",
                "オンコール",
                "名詞,一般",
                "オンコール",
            ),
            (
                "キーゴールインジケーターを定める。",
                "キーゴールインジケーター",
                "名詞,一般",
                "キーゴールインジケーター",
            ),
            (
                "キーパフォーマンスインジケーターを測る。",
                "キーパフォーマンスインジケーター",
                "名詞,一般",
                "キーパフォーマンスインジケーター",
            ),
            (
                "意思決定する。",
                "意思決定",
                "名詞,サ変接続",
                "イシケッテイ",
            ),
            (
                "ピアレビューする。",
                "ピアレビュー",
                "名詞,サ変接続",
                "ピアレビュー",
            ),
            (
                "コントラクティングする。",
                "コントラクティング",
                "名詞,サ変接続",
                "コントラクティング",
            ),
            (
                "オンボーディングする。",
                "オンボーディング",
                "名詞,サ変接続",
                "オンボーディング",
            ),
            (
                "発達の最近接領域を学ぶ。",
                "発達の最近接領域",
                "名詞,一般",
                "ハッタツノサイキンセツリョウイキ",
            ),
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens.iter().any(|t| &*t.surface == surface
                    && t.pos.starts_with(pos)
                    && &*t.reading == reading
                    && t.is_known),
                "{name}: {text}: {tokens:?}"
            );
            for token in &tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        let tokens = analyzer.tokenize("この変更はしません。");
        assert!(tokens.iter().any(|t| t.is_negation()), "{name}: {tokens:?}");
        assert!(!tokens.iter().any(|t| t.base_form.contains("羽島線")));
        let tokens = analyzer.tokenize("安定した仕事をやろう。");
        assert!(
            tokens
                .iter()
                .any(|t| &*t.base_form == "やる" && &*t.conj_form == "未然ウ接続"),
            "{name}: {tokens:?}"
        );
        assert!(
            tokens
                .iter()
                .any(|t| &*t.surface == "た" && t.pos.starts_with("助動詞"))
        );
        for text in [
            "私たちが考える。",
            "若い人が集まる。",
            "悪いことをしない。",
            "優しさを伝える。",
            "規則のもとで動く。",
            "今すぐ考える。",
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                !tokens.iter().any(|t| t.pos.starts_with("名詞,固有名詞")),
                "{name}: {text}: {tokens:?}"
            );
        }
        let tokens = analyzer.tokenize("十ぷん待つ。");
        let reading: String = tokens
            .iter()
            .take_while(|t| t.end <= "十ぷん".len())
            .map(|t| &*t.reading)
            .collect();
        assert_eq!(reading, "ジュップン", "{name}: {tokens:?}");
        // 正規化で同音になった件/軒・台/代の元の漢字は推測しない。
        for (text, surface) in [
            ("二けんの家", "けん"),
            ("三けんの案件", "けん"),
            ("十だいの人", "だい"),
            ("十だいの車", "だい"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens.iter().any(|t| &*t.surface == surface
                    && &*t.base_form == surface
                    && t.pos.starts_with("名詞,接尾,助数詞")),
                "{name}: {text}: {tokens:?}"
            );
        }
        // 実在の人名・組織・作品名は、一般語の削除とは別に保つ。
        for (text, surface) in [
            ("夏目漱石の本", "夏目漱石"),
            ("リクルートの採用", "リクルート"),
            ("エデンの東を読む", "エデンの東"),
            ("モーニング娘。が好き", "モーニング娘。"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens
                    .iter()
                    .any(|t| &*t.surface == surface && t.pos.starts_with("名詞,固有名詞")),
                "{name}: {text}: {tokens:?}"
            );
        }
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_alphabet_and_followup_vocabulary() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for letter in ('A'..='Z').chain('a'..='z') {
            let text = format!("{letter}を選ぶ。");
            let tokens = analyzer.tokenize(&text);
            let token = &tokens[0];
            assert_eq!(&*token.surface, letter.to_string(), "{name}: {tokens:?}");
            assert_eq!(&*token.base_form, &*token.surface);
            assert_eq!(&*token.pos, "記号,アルファベット,*,*");
            assert!(token.is_known, "{name}: {tokens:?}");
            assert!(!token.reading.is_empty());
        }
        for (text, surface, pos, reading) in [
            ("PDDSを回す。", "PDDS", "名詞,一般", "ピーディーディーエス"),
            ("QAする。", "QA", "名詞,サ変接続", "キューエー"),
            ("DRIを決める。", "DRI", "名詞,一般", "ディーアールアイ"),
            (
                "TTPSする。",
                "TTPS",
                "名詞,サ変接続",
                "ティーティーピーエス",
            ),
            ("マルマルを選ぶ。", "マルマル", "名詞,一般", "マルマル"),
            ("マネする。", "マネ", "名詞,サ変接続", "マネ"),
            ("ブレが少ない。", "ブレ", "名詞,一般", "ブレ"),
            ("Systems", "Systems", "名詞,一般", "システムズ"),
            ("Plans", "Plans", "名詞,一般", "プランズ"),
            ("Problems", "Problems", "名詞,一般", "プロブレムズ"),
            ("Mode", "Mode", "名詞,一般", "モード"),
            ("INSIDER", "INSIDER", "名詞,一般", "インサイダー"),
            ("パクル", "パクル", "動詞,自立", "パクル"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens.iter().any(|t| &*t.surface == surface
                    && t.pos.starts_with(pos)
                    && &*t.reading == reading
                    && t.is_known),
                "{name}: {text}: {tokens:?}"
            );
        }
        for (text, form) in [("ブレない。", "未然形"), ("ブレます。", "連用形")] {
            let tokens = analyzer.tokenize(text);
            let token = &tokens[0];
            assert!(token.is_known && token.pos.starts_with("動詞,自立"));
            assert_eq!(&*token.base_form, "ブレる", "{name}: {tokens:?}");
            assert_eq!(&*token.conj_form, form, "{name}: {tokens:?}");
            assert!(tokens[1].pos.starts_with("助動詞"), "{name}: {tokens:?}");
        }
        for (text, surfaces) in [
            ("アウトプットタス時間", vec!["アウトプット", "タス", "時間"]),
            ("タスオフィス", vec!["タス", "オフィス"]),
            ("マルマルステップ", vec!["マルマル", "ステップ"]),
            ("マインドフルアプローチ", vec!["マインドフル", "アプローチ"]),
            ("コーヒードリッパ", vec!["コーヒー", "ドリッパ"]),
        ] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(
                tokens.iter().map(|t| &*t.surface).collect::<Vec<_>>(),
                surfaces
            );
            assert!(tokens.iter().all(|t| t.is_known), "{name}: {tokens:?}");
            for token in &tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        // 英字の追加で既存の略語や、未登録の英単語を一文字ずつに割らない。
        for text in [
            "KPI", "zxqv", "abcxyz", "Zorvexly", "in", "Do", "HIGH", "ax",
        ] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens.len(), 1, "{name}: {text}: {tokens:?}");
            assert_eq!(&*tokens[0].surface, text);
            assert_eq!(tokens[0].is_known, text == "KPI");
        }
        // 数詞と未達成が隣接する文脈では、安い英字 I が KP / I の経路を作る。
        let tokens = analyzer.tokenize("二KPI未達成、三KPI達成。");
        assert_eq!(
            tokens.iter().filter(|t| &*t.surface == "KPI").count(),
            2,
            "{name}: {tokens:?}"
        );
        assert!(!tokens.iter().any(|t| matches!(&*t.surface, "KP" | "I")));
        // 数詞の後の英字は、登録後も単位として読む。
        for (text, surface, reading) in [("10A", "A", "アンペア"), ("10L", "L", "リットル")]
        {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens
                    .iter()
                    .any(|t| &*t.surface == surface && &*t.reading == reading)
            );
        }
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_software_corpus() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        // 一般語の固有名詞登録を外しても、語とその読みを保つ。
        for (text, surface, pos, reading) in [
            ("戻り値を返す。", "戻り値", "名詞,一般", "モドリチ"),
            (
                "プロンプトを書く。",
                "プロンプト",
                "名詞,一般",
                "プロンプト",
            ),
            (
                "ピアコードレビューを行う。",
                "ピアコードレビュー",
                "名詞,一般",
                "ピアコードレビュー",
            ),
            (
                "コードレビューする。",
                "コードレビュー",
                "名詞,一般",
                "コードレビュー",
            ),
            ("モックを使う。", "モック", "名詞,一般", "モック"),
            ("AIのAPIを使う。", "AI", "名詞,一般", "エーアイ"),
            ("AIのAPIを使う。", "API", "名詞,一般", "エーピーアイ"),
            ("デプロイする。", "デプロイ", "名詞,サ変接続", "デプロイ"),
            (
                "リンティングする。",
                "リンティング",
                "名詞,サ変接続",
                "リンティング",
            ),
            (
                "ヌルオブジェクトを返す。",
                "ヌルオブジェクト",
                "名詞,一般",
                "ヌルオブジェクト",
            ),
            (
                "フレーキーなテスト。",
                "フレーキー",
                "名詞,形容動詞語幹",
                "フレーキー",
            ),
            (
                "NotebookLMを使う。",
                "NotebookLM",
                "名詞,固有名詞",
                "ノートブックエルエム",
            ),
            ("Canvaを使う。", "Canva", "名詞,固有名詞", "キャンバ"),
            ("Coworkを使う。", "Cowork", "名詞,固有名詞", "コワーク"),
            ("髙橋さん。", "髙橋", "名詞,固有名詞,人名,姓", "タカハシ"),
            ("効率を爆上げする。", "爆上げ", "名詞,サ変接続", "バクアゲ"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens.iter().any(|t| &*t.surface == surface
                    && t.pos.starts_with(pos)
                    && &*t.reading == reading
                    && t.is_known),
                "{name}: {text}: {tokens:?}"
            );
            for token in &tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        // 壊れた発音「ソフトーェア」が、複合語でも単語に分かれても残らない。
        let tokens = analyzer.tokenize("ソフトウェア開発");
        assert_eq!(
            tokens.iter().map(|t| &*t.pronunciation).collect::<String>(),
            "ソフトウェアカイハツ",
            "{name}: {tokens:?}"
        );
        assert!(tokens.iter().all(|t| !t.pos.starts_with("名詞,固有名詞")));
        // 「第十」の姓に引きずられて「章」をアキラと読まない。
        let tokens = analyzer.tokenize("第十章");
        assert_eq!(
            tokens.iter().map(|t| &*t.surface).collect::<Vec<_>>(),
            ["第", "十", "章"],
            "{name}: {tokens:?}"
        );
        assert_eq!(&*tokens[2].reading, "ショウ");
        assert!(tokens[2].pos.starts_with("名詞,接尾,助数詞"));
        let tokens = analyzer.tokenize("二まいのピザ");
        assert_eq!(
            tokens.iter().map(|t| &*t.surface).collect::<Vec<_>>(),
            ["二", "まい", "の", "ピザ"],
            "{name}: {tokens:?}"
        );
        assert!(tokens[1].pos.starts_with("名詞,接尾,助数詞"));
        assert_eq!(&*tokens[1].base_form, "枚");
        assert!(tokens[2].pos.starts_with("助詞"));
        let tokens = analyzer.tokenize("きれいな図");
        assert_eq!(
            tokens.iter().map(|t| &*t.surface).collect::<Vec<_>>(),
            ["きれい", "な", "図"],
            "{name}: {tokens:?}"
        );
        assert!(tokens[1].pos.starts_with("助動詞"));
        // 例示用の識別子を辞書に入れたり、一文字ずつに割ったりしない。
        for text in ["TextOptions", "getSquareRoot", "Zorvexly"] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens.len(), 1, "{name}: {text}: {tokens:?}");
            assert_eq!(&*tokens[0].surface, text);
            assert!(!tokens[0].is_known);
        }
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_remaining_unknowns() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (text, surface, base, reading, pos) in [
            (
                "フィゥーチャー型を返す。",
                "フィゥーチャー",
                "フューチャー",
                "フューチャー",
                "名詞,一般",
            ),
            (
                "ストゥリームを処理する。",
                "ストゥリーム",
                "ストリーム",
                "ストリーム",
                "名詞,一般",
            ),
            ("ノゥトを書く。", "ノゥト", "ノート", "ノート", "名詞,一般"),
            (
                "デュレイションを指定する。",
                "デュレイション",
                "デュレーション",
                "デュレーション",
                "名詞,一般",
            ),
            ("イント型を使う。", "イント", "int", "イント", "名詞,一般"),
            (
                "リクウェストする。",
                "リクウェスト",
                "リクエスト",
                "リクエスト",
                "名詞,サ変接続",
            ),
            (
                "イマックスを使う。",
                "イマックス",
                "イーマックス",
                "イーマックス",
                "名詞,固有名詞",
            ),
            (
                "ジェミニリブを使う。",
                "ジェミニリブ",
                "ジェミニライブ",
                "ジェミニライブ",
                "名詞,固有名詞",
            ),
            (
                "キンドゥルを使う。",
                "キンドゥル",
                "キンドル",
                "キンドル",
                "名詞,固有名詞",
            ),
            (
                "マイクロソフトアジャー",
                "アジャー",
                "アジュール",
                "アジュール",
                "名詞,固有名詞",
            ),
            (
                "Anthropicのモデル。",
                "Anthropic",
                "Anthropic",
                "アンソロピック",
                "名詞,固有名詞,組織",
            ),
            (
                "OpenAIのモデル。",
                "OpenAI",
                "OpenAI",
                "オープンエーアイ",
                "名詞,固有名詞,組織",
            ),
            (
                "オープンAIのモデル。",
                "オープンAI",
                "OpenAI",
                "オープンエーアイ",
                "名詞,固有名詞,組織",
            ),
            (
                "オープンエーアイ社。",
                "オープンエーアイ",
                "OpenAI",
                "オープンエーアイ",
                "名詞,固有名詞,組織",
            ),
            (
                "ChatGPTを使う。",
                "ChatGPT",
                "ChatGPT",
                "チャットジーピーティー",
                "名詞,固有名詞,一般",
            ),
            (
                "DeepSeekを使う。",
                "DeepSeek",
                "DeepSeek",
                "ディープシーク",
                "名詞,固有名詞,一般",
            ),
            (
                "Copilotを使う。",
                "Copilot",
                "Copilot",
                "コパイロット",
                "名詞,固有名詞,一般",
            ),
            (
                "Grokを使う。",
                "Grok",
                "Grok",
                "グロック",
                "名詞,固有名詞,一般",
            ),
            (
                "Perplexityを使う。",
                "Perplexity",
                "Perplexity",
                "パープレキシティ",
                "名詞,固有名詞,一般",
            ),
            (
                "パープレクシティーを使う。",
                "パープレクシティー",
                "パープレキシティ",
                "パープレキシティ",
                "名詞,固有名詞,一般",
            ),
            (
                "Hugging Faceのモデル。",
                "Hugging Face",
                "Hugging Face",
                "ハギングフェイス",
                "名詞,固有名詞,組織",
            ),
            (
                "コヒアーのモデル。",
                "コヒアー",
                "Cohere",
                "コヒア",
                "名詞,固有名詞,組織",
            ),
            (
                "Notionを使う。",
                "Notion",
                "Notion",
                "ノーション",
                "名詞,固有名詞",
            ),
            (
                "ミュータブルな状態。",
                "ミュータブル",
                "ミュータブル",
                "ミュータブル",
                "名詞,形容動詞語幹",
            ),
            (
                "ブランチをリベースする。",
                "リベース",
                "リベース",
                "リベース",
                "名詞,サ変接続",
            ),
            (
                "ABテストを行う。",
                "ABテスト",
                "ABテスト",
                "エービーテスト",
                "名詞,サ変接続",
            ),
            ("オンになっている。", "オン", "オン", "オン", "名詞,一般"),
            ("クイックWins", "Wins", "Wins", "ウィンズ", "名詞,一般"),
            (
                "Meta Platformsの製品。",
                "Platforms",
                "Platforms",
                "プラットフォームズ",
                "名詞,一般",
            ),
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens.iter().any(|t| &*t.surface == surface
                    && &*t.base_form == base
                    && &*t.reading == reading
                    && t.pos.starts_with(pos)
                    && t.is_known),
                "{name}: {text}: {tokens:?}"
            );
            for token in &tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        // 文脈を確認できない OCR 候補、例示用識別子、意図的に除いた人名は復活させない。
        for text in [
            "AAI",
            "サプレッション",
            "TextOptions",
            "getSquareRoot",
            "Zorvexly",
            "OpenAIHelper",
            "パウロ",
        ] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens.len(), 1, "{name}: {text}: {tokens:?}");
            assert_eq!(&*tokens[0].surface, text);
            assert!(!tokens[0].is_known, "{name}: {text}: {tokens:?}");
        }
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_reviewed_entries_preserve_grammar() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (text, verb, base) in [
            ("思い込まない。", "思い込ま", "思い込む"),
            ("見せつけない。", "見せつけ", "見せつける"),
        ] {
            let tokens = analyzer.tokenize(text);
            let token = tokens.iter().find(|t| &*t.surface == verb).unwrap();
            assert_eq!(&*token.base_form, base);
            assert!(!token.conj_type.is_empty());
            assert_eq!(&*token.conj_form, "未然形");
            assert!(tokens.iter().any(|t| t.is_negation()), "{name}: {tokens:?}");
        }
        let tokens = analyzer.tokenize("その場合は不足する。");
        assert!(tokens.iter().any(|t| &*t.surface == "場合"));
        assert!(!tokens.iter().any(|t| &*t.surface == "その場"));
        let token = tokens.iter().find(|t| &*t.surface == "不足").unwrap();
        assert_eq!(&*token.reading, "フソク");
        assert!(token.pos.starts_with("名詞,サ変接続"));
        for text in ["Git19", "STEP2", "STEP5", "STEP6"] {
            let tokens = analyzer.tokenize(text);
            let expected = if text.starts_with("Git") {
                "Git"
            } else {
                "STEP"
            };
            assert_eq!(&*tokens[0].surface, expected, "{name}: {tokens:?}");
            assert!(
                tokens
                    .iter()
                    .skip(1)
                    .all(|t| t.pos.starts_with("名詞,数") && t.is_known && !t.reading.is_empty()),
                "{name}: {tokens:?}"
            );
        }
        for (text, unit, reading) in [
            ("970mAh", "mAh", "ミリアンペアアワー"),
            ("2GB", "GB", "ギガバイト"),
            ("15mL", "mL", "ミリリットル"),
        ] {
            let tokens = analyzer.tokenize(text);
            let token = tokens.last().unwrap();
            assert_eq!(&*token.surface, unit, "{name}: {tokens:?}");
            assert!(token.pos.starts_with("名詞,接尾,助数詞"));
            assert_eq!(&*token.reading, reading);
            assert!(
                tokens[..tokens.len() - 1]
                    .iter()
                    .all(|t| t.pos.starts_with("名詞,数"))
            );
        }
        for (text, reading) in [
            ("GitHubActions", "ギットハブアクションズ"),
            ("Sonnet", "ソネット"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens.len(), 1, "{name}: {tokens:?}");
            assert!(tokens[0].is_known);
            assert_eq!(&*tokens[0].reading, reading);
        }
        for (surface, reading) in [("漏洩", "ロウセツ"), ("D.C.", "ダカーポ")] {
            let entries = analyzer.dictionary().lookup(surface).unwrap();
            assert!(
                entries
                    .iter()
                    .any(|(end, es)| *end == surface.len()
                        && es.iter().any(|e| &*e.reading == reading)),
                "{name}: {surface}"
            );
        }
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_md_corpus_readings_and_grammar() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (text, surface, reading, pos) in [
            ("ホワイソを繰り返す。", "ホワイソ", "ホワイソ", "名詞,一般"),
            (
                "サティスファイスする。",
                "サティスファイス",
                "サティスファイス",
                "名詞,サ変接続",
            ),
            (
                "プレモーテムを行う。",
                "プレモーテム",
                "プレモーテム",
                "名詞,一般",
            ),
            (
                "ファネルモデルを作る。",
                "ファネル",
                "ファネル",
                "名詞,一般",
            ),
            (
                "FoundX Startupの資料。",
                "FoundX",
                "ファウンドエックス",
                "名詞,固有名詞,一般",
            ),
            ("Startupの資料。", "Startup", "スタートアップ", "名詞,一般"),
            (
                "kikitoriのサービス。",
                "kikitori",
                "キキトリ",
                "名詞,固有名詞,組織",
            ),
            (
                "ELSEVIERの書籍。",
                "ELSEVIER",
                "エルゼビア",
                "名詞,固有名詞,組織",
            ),
            ("caféに行く。", "café", "カフェ", "名詞,一般"),
            (
                "五W一Hで考える。",
                "五W一H",
                "ゴダブリューイチエイチ",
                "名詞,一般",
            ),
            (
                "六W三Hで考える。",
                "六W三H",
                "ロクダブリューサンエイチ",
                "名詞,一般",
            ),
            ("一まん点の商品。", "まん", "マン", "名詞,数"),
            ("外れ値を調べる。", "外れ値", "ハズレチ", "名詞,一般"),
            ("体言止めを使う。", "体言止め", "タイゲンドメ", "名詞,一般"),
            (
                "色鮮やかな画像。",
                "色鮮やか",
                "イロアザヤカ",
                "名詞,形容動詞語幹",
            ),
            ("イシューを探す。", "イシュー", "イシュー", "名詞,一般"),
            (
                "要件定義を進める。",
                "要件定義",
                "ヨウケンテイギ",
                "名詞,一般",
            ),
            (
                "温室効果ガスを減らす。",
                "温室効果ガス",
                "オンシツコウカガス",
                "名詞,一般",
            ),
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens.iter().any(|t| &*t.surface == surface
                    && &*t.reading == reading
                    && t.pos.starts_with(pos)
                    && t.is_known),
                "{name}: {text}: {tokens:?}"
            );
            for token in &tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        for text in [
            "最初のところで止める。",
            "どの人に聞く。",
            "実用最小限の製品を作る。",
            "一まん点の商品。",
            "M8のネジ。",
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                !tokens.iter().any(|t| matches!(
                    &*t.surface,
                    "のところ" | "どの人" | "実用最小限の製品" | "まん点" | "M8"
                )),
                "{name}: {text}: {tokens:?}"
            );
        }
        // 同形の健全な読み、任意の英字識別子、作品名は維持する。
        for (text, surface, reading) in [
            ("満点を取る。", "満点", "マンテン"),
            ("戻り値を返す。", "戻り値", "モドリチ"),
            ("むしろを編む。", "むしろ", "ムシロ"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens
                    .iter()
                    .any(|t| &*t.surface == surface && &*t.reading == reading),
                "{name}: {text}: {tokens:?}"
            );
        }
        for text in ["StartupHelper", "teamster", "パウロ"] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens.len(), 1, "{name}: {text}: {tokens:?}");
            assert!(!tokens[0].is_known, "{name}: {text}: {tokens:?}");
        }
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_explanatory_vocabulary_and_readings() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (word, reading, pronunciation) in [
            ("あらすじ", "アラスジ", "アラスジ"),
            ("キービジュアル", "キービジュアル", "キービジュアル"),
            ("跗蹠", "フショ", "フショ"),
            ("閉球", "ヘイキュウ", "ヘイキュー"),
            ("閉近傍", "ヘイキンボウ", "ヘイキンボー"),
            ("擬ベクトル", "ギベクトル", "ギベクトル"),
            ("陪法線", "ハイホウセン", "ハイホーセン"),
        ] {
            let text = format!("{word}を確認する。");
            let tokens = analyzer.tokenize(&text);
            assert_eq!(&*tokens[0].surface, word, "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].pos, "名詞,一般,*,*", "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].reading, reading, "{name}: {tokens:?}");
            assert_eq!(
                &*tokens[0].pronunciation, pronunciation,
                "{name}: {tokens:?}"
            );
            assert!(tokens[0].is_known, "{name}: {tokens:?}");
            assert_eq!(&*tokens[1].surface, "を", "{name}: {tokens:?}");
            for token in tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        for (word, base, pronunciation) in [
            ("Rust", "Rust", "ラスト"),
            ("ChromeOS", "ChromeOS", "クロームオーエス"),
            ("Youtube", "YouTube", "ユーチューブ"),
        ] {
            let tokens = analyzer.tokenize(&format!("{word}を使う。"));
            assert_eq!(&*tokens[0].surface, word, "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].base_form, base, "{name}: {tokens:?}");
            assert_eq!(
                &*tokens[0].pronunciation, pronunciation,
                "{name}: {tokens:?}"
            );
            assert!(tokens[0].is_known, "{name}: {tokens:?}");
            assert_eq!(&*tokens[1].surface, "を", "{name}: {tokens:?}");
        }
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_scientific_readings_and_homographs() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (word, reading, pronunciation) in [
            ("光電効果", "コウデンコウカ", "コーデンコーカ"),
            ("光電子", "コウデンシ", "コーデンシ"),
            ("半透膜", "ハントウマク", "ハントーマク"),
            ("電解質", "デンカイシツ", "デンカイシツ"),
            ("モル質量", "モルシツリョウ", "モルシツリョー"),
            ("pH", "ピーエイチ", "ピーエイチ"),
        ] {
            let text = format!("{word}を調べる。");
            let tokens = analyzer.tokenize(&text);
            assert_eq!(&*tokens[0].surface, word, "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].pos, "名詞,一般,*,*", "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].reading, reading, "{name}: {tokens:?}");
            assert_eq!(
                &*tokens[0].pronunciation, pronunciation,
                "{name}: {tokens:?}"
            );
            assert!(tokens[0].is_known, "{name}: {tokens:?}");
            assert_eq!(&*tokens[1].surface, "を", "{name}: {tokens:?}");
            for token in tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        for (text, reading, pos, following) in [
            ("水和する。", "スイワ", "名詞,サ変接続,*,*", "する"),
            (
                "水和さんに会う。",
                "ミズワ",
                "名詞,固有名詞,人名,姓",
                "さん",
            ),
        ] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(&*tokens[0].surface, "水和", "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].reading, reading, "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].pos, pos, "{name}: {tokens:?}");
            assert_eq!(&*tokens[1].surface, following, "{name}: {tokens:?}");
        }
        for (text, word, reading) in [
            ("長さを測る。", "長さ", "ナガサ"),
            ("高さを測る。", "高さ", "タカサ"),
            ("速さを測る。", "速さ", "ハヤサ"),
            ("八寸高さを測る。", "高さ", "タカサ"),
        ] {
            let tokens = analyzer.tokenize(text);
            let start = text.find(word).unwrap();
            let parts: Vec<_> = tokens
                .iter()
                .filter(|t| t.start >= start && t.end <= start + word.len())
                .collect();
            let actual_reading: String = parts.iter().map(|t| &*t.reading).collect();
            assert_eq!(actual_reading, reading, "{name}: {tokens:?}");
            assert!(
                parts.iter().all(|t| !t.pos.starts_with("名詞,固有名詞,")),
                "{name}: {tokens:?}"
            );
        }
        let tokens = analyzer.tokenize("エタノール分子中を調べる。");
        assert_eq!(&*tokens[0].surface, "エタノール分子", "{name}: {tokens:?}");
        assert_eq!(
            &*tokens[0].reading, "エタノールブンシ",
            "{name}: {tokens:?}"
        );
        assert_eq!(&*tokens[1].surface, "中", "{name}: {tokens:?}");
        assert_eq!(&*tokens[1].reading, "チュウ", "{name}: {tokens:?}");
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_security_terms_and_identifier_boundaries() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (word, reading) in [
            ("AppArmor", "アップアーマー"),
            ("LSM", "エルエスエム"),
            ("LKM", "エルケーエム"),
            ("RSBAC", "アールエスビーエーシー"),
            ("grub", "グラブ"),
            ("timelesz", "タイムレス"),
            ("VCF", "ブイシーエフ"),
        ] {
            let text = format!("{word}を使う。");
            let tokens = analyzer.tokenize(&text);
            assert_eq!(&*tokens[0].surface, word, "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].reading, reading, "{name}: {tokens:?}");
            assert!(tokens[0].is_known, "{name}: {tokens:?}");
            assert_eq!(&*tokens[1].surface, "を", "{name}: {tokens:?}");
        }
        for text in [
            "LSMfoo",
            "LKMmod",
            "AppArmory",
            "grubstake",
            "timeleszLive",
            "VCFfoo",
            "VCFs",
        ] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens.len(), 1, "{name}: {text}: {tokens:?}");
            assert!(!tokens[0].is_known, "{name}: {text}: {tokens:?}");
        }
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_general_news_vocabulary() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (word, reading) in [
            ("戦闘機", "セントウキ"),
            ("スポーツ選手", "スポーツセンシュ"),
            ("野球界", "ヤキュウカイ"),
            ("機体記号", "キタイキゴウ"),
            ("国際空港", "コクサイクウコウ"),
            ("大統領専用機", "ダイトウリョウセンヨウキ"),
            ("国防長官", "コクボウチョウカン"),
            ("消防士", "ショウボウシ"),
        ] {
            let text = format!("{word}を確認する。");
            let tokens = analyzer.tokenize(&text);
            let parts: Vec<_> = tokens.iter().filter(|t| t.end <= word.len()).collect();
            let actual_reading: String = parts.iter().map(|t| &*t.reading).collect();
            assert_eq!(actual_reading, reading, "{name}: {tokens:?}");
            assert!(
                parts
                    .iter()
                    .all(|t| t.is_known && !t.pos.starts_with("名詞,固有名詞,")),
                "{name}: {tokens:?}"
            );
            assert_eq!(&*tokens[parts.len()].surface, "を", "{name}: {tokens:?}");
        }
        let tokens = analyzer.tokenize("試合中に話す。");
        assert_eq!(&*tokens[0].surface, "試合", "{name}: {tokens:?}");
        assert_eq!(&*tokens[1].surface, "中", "{name}: {tokens:?}");
        assert_eq!(&*tokens[1].pronunciation, "チュー", "{name}: {tokens:?}");
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_modern_terms_and_width_variants() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (surface, reading, pos) in [
            ("GPT", "ジーピーティー", "名詞,一般"),
            ("KPI", "ケーピーアイ", "名詞,一般"),
            ("PDCA", "ピーディーシーエー", "名詞,一般"),
            ("BCP", "ビーシーピー", "名詞,一般"),
            ("NICT", "エヌアイシーティー", "名詞,固有名詞,組織"),
            ("TSMC", "ティーエスエムシー", "名詞,固有名詞,組織"),
            ("DX", "ディーエックス", "名詞,一般"),
            ("GX", "ジーエックス", "名詞,一般"),
            ("ZEB", "ゼブ", "名詞,一般"),
            ("FOIP", "フォイップ", "名詞,固有名詞,一般"),
            ("SOBO", "ソーボー", "名詞,固有名詞,一般"),
            ("CPTPP", "シーピーティーピーピー", "名詞,固有名詞,一般"),
        ] {
            let fullwidth: String = surface
                .chars()
                .map(|c| char::from_u32(c as u32 + 0xfee0).unwrap())
                .collect();
            for spelling in [surface, &fullwidth] {
                let text = format!("{spelling}を調べる。");
                let tokens = analyzer.tokenize(&text);
                assert!(
                    tokens.iter().any(|t| &*t.surface == spelling
                        && &*t.reading == reading
                        && &*t.base_form == surface
                        && t.pos.starts_with(pos)
                        && t.is_known),
                    "{name}: {text}: {tokens:?}"
                );
                for t in tokens {
                    assert_eq!(&text[t.start..t.end], &*t.surface);
                }
            }
        }
        for (text, surface, reading, pos) in [
            ("避難所を設ける。", "避難所", "ヒナンジョ", "名詞,一般"),
            ("減災に取り組む。", "減災", "ゲンサイ", "名詞,サ変接続"),
            (
                "利活用を検討する。",
                "利活用",
                "リカツヨウ",
                "名詞,サ変接続",
            ),
            (
                "特別会計に計上する。",
                "特別会計",
                "トクベツカイケイ",
                "名詞,一般",
            ),
            (
                "高付加価値のサービス。",
                "付加価値",
                "フカカチ",
                "名詞,一般",
            ),
            ("委員会議了。", "委員会", "イインカイ", "名詞,一般"),
            ("所謂専門家の意見。", "所謂", "イワユル", "連体詞"),
            ("うしろへ動く。", "うしろ", "ウシロ", "名詞,一般"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens.iter().any(|t| &*t.surface == surface
                    && &*t.reading == reading
                    && t.pos.starts_with(pos)
                    && t.is_known),
                "{name}: {text}: {tokens:?}"
            );
        }
        // 略語の品詞・読みの修正で、別の語や同形の別読みを消さない。
        for (text, surface, reading) in [
            ("参加者一人一人の意見。", "一人一人", "ヒトリヒトリ"),
            ("一年も待った。", "一年", "イチネン"),
            ("一週間の予定。", "一週間", "イッシュウカン"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens
                    .iter()
                    .any(|t| &*t.surface == surface && &*t.reading == reading),
                "{name}: {text}: {tokens:?}"
            );
        }
        for (surface, reading) in [("IT", "イット"), ("一人", "カズト")] {
            assert!(
                analyzer
                    .dictionary()
                    .lookup(surface)
                    .unwrap()
                    .iter()
                    .any(|(end, entries)| *end == surface.len()
                        && entries.iter().any(|e| &*e.reading == reading)),
                "{name}: {surface}: {reading}"
            );
        }
        for text in ["GPTs", "GPTHelper", "CPTPPHelper"] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens.len(), 1, "{name}: {text}: {tokens:?}");
            assert!(!tokens[0].is_known, "{name}: {text}: {tokens:?}");
        }
        for text in ["COP29", "ＣＯＰ29"] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens.iter().any(|t| t.pos.starts_with("名詞,数")),
                "{name}: {text}: {tokens:?}"
            );
        }
        let tokens = analyzer.tokenize("座が何度も和んだ。");
        assert!(tokens.iter().any(|t| &*t.surface == "座"));
        assert!(
            tokens
                .iter()
                .any(|t| &*t.surface == "が" && t.pos.starts_with("助詞"))
        );
        assert!(!tokens.iter().any(|t| &*t.surface == "座が"));
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_dicts_unicode_reading_and_byte_offsets() {
    for name in ["ipadic", "ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (text, reading) in [
            ("ｶﾞｯｺｳ", "ガッコウ"),
            ("ｳﾞｨｰﾅｽ", "ヴィーナス"),
            ("ＡＩ", "エーアイ"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(
                tokens.iter().map(|t| &*t.reading).collect::<String>(),
                reading,
                "{name}: {tokens:?}"
            );
            assert_eq!(tokens.iter().map(|t| &*t.surface).collect::<String>(), text);
            for token in tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        for c in [
            '\u{2A700}',
            '\u{2B740}',
            '\u{2B820}',
            '\u{2CEB0}',
            '\u{2EBF0}',
            '\u{2F800}',
            '\u{30000}',
            '\u{31350}',
            '\u{323B0}',
        ] {
            let text = format!(" {c} ");
            let tokens = analyzer.tokenize(&text);
            assert_eq!(tokens.len(), 1, "{name}: {tokens:?}");
            assert_ne!(
                tokens[0].coarse_pos(),
                hasami::CoarsePos::Symbol,
                "{name}: {tokens:?}"
            );
            assert_eq!(&text[tokens[0].start..tokens[0].end], &*tokens[0].surface);
        }
    }
}

// 一般名詞の読みと、同形の姓・機能語・英字の境界を配布辞書で確かめる。
#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_general_terms_readings_and_grammar() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (word, reading, pronunciation) in [
            ("本作", "ホンサク", "ホンサク"),
            ("本問", "ホンモン", "ホンモン"),
            ("米作り", "コメヅクリ", "コメズクリ"),
            ("裁判員裁判", "サイバンインサイバン", "サイバンインサイバン"),
            ("分子量", "ブンシリョウ", "ブンシリョー"),
            ("正孔", "セイコウ", "セイコー"),
            ("閉回路", "ヘイカイロ", "ヘイカイロ"),
            ("MOSFET", "モスフェット", "モスフェット"),
            ("pn接合", "ピーエヌセツゴウ", "ピーエヌセツゴー"),
            ("男性アイドル", "ダンセイアイドル", "ダンセイアイドル"),
            ("情報番組", "ジョウホウバングミ", "ジョーホーバングミ"),
        ] {
            let text = format!("{word}を確認する。");
            let tokens = analyzer.tokenize(&text);
            let token = &tokens[0];
            assert_eq!(&*token.surface, word, "{name}: {tokens:?}");
            assert_eq!(&*token.pos, "名詞,一般,*,*", "{name}: {tokens:?}");
            assert_eq!(&*token.reading, reading, "{name}: {tokens:?}");
            assert_eq!(&*token.pronunciation, pronunciation, "{name}: {tokens:?}");
            assert_eq!(&*token.base_form, word);
            assert!(token.is_known);
            assert_eq!(&*tokens[1].surface, "を");
            assert!(tokens[1].pos.starts_with("助詞"));
            for token in tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        for (text, surname, reading) in [
            ("本作さんに会う。", "本作", "モトサク"),
            ("本問氏に話す。", "本問", "ホントイ"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(&*tokens[0].surface, surname);
            assert_eq!(&*tokens[0].reading, reading);
            assert!(tokens[0].pos.starts_with("名詞,固有名詞,人名"));
        }
        for (text, surfaces, pos) in [
            ("わたしたちの予定だ。", ["わたし", "たち"], "名詞,代名詞"),
            ("予定通りに作業する。", ["予定", "通り"], "名詞,サ変接続"),
            ("思慮深い判断をする。", ["思慮", "深い"], "名詞,一般"),
            ("ある子供たちに話す。", ["ある", "子供"], "連体詞"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert_eq!([&*tokens[0].surface, &*tokens[1].surface], surfaces);
            assert!(tokens[0].pos.starts_with(pos));
        }
        let tokens = analyzer.tokenize("思慮深い判断をする。");
        assert!(tokens[1].pos.starts_with("形容詞"));
        for text in ["MOSFETs", "MOSFETfoo"] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens.len(), 1, "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].surface, text);
        }
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_common_terms_and_ascii_identifier_boundaries() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (word, reading, pronunciation) in [
            ("T細胞", "ティーサイボウ", "ティーサイボー"),
            ("リンパ球", "リンパキュウ", "リンパキュー"),
            ("波動関数", "ハドウカンスウ", "ハドーカンスー"),
            ("トークン", "トークン", "トークン"),
            ("通常国会", "ツウジョウコッカイ", "ツージョーコッカイ"),
            (
                "内閣府特命担当大臣",
                "ナイカクフトクメイタントウダイジン",
                "ナイカクフトクメイタントーダイジン",
            ),
        ] {
            let text = format!("{word}を調べる。");
            let tokens = analyzer.tokenize(&text);
            assert_eq!(&*tokens[0].surface, word, "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].reading, reading, "{name}: {tokens:?}");
            assert_eq!(
                &*tokens[0].pronunciation, pronunciation,
                "{name}: {tokens:?}"
            );
            assert_eq!(&*tokens[0].pos, "名詞,一般,*,*", "{name}: {tokens:?}");
            assert!(tokens[0].is_known);
            assert_eq!(&*tokens[1].surface, "を");
            for token in tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        for (word, reading) in [
            ("Debian", "デビアン"),
            ("Desktop", "デスクトップ"),
            ("Kernel", "カーネル"),
        ] {
            let text = format!("{word}を使う。");
            let tokens = analyzer.tokenize(&text);
            assert_eq!(&*tokens[0].surface, word, "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].reading, reading, "{name}: {tokens:?}");
            assert!(tokens[0].is_known);
        }
        for text in [
            "Debians",
            "Debianized",
            "Debianfoo",
            "DesktopWindow",
            "Desktopify",
            "Desktopfoo",
            "Kernelized",
            "Kernelfoo",
        ] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens.len(), 1, "{name}: {text}: {tokens:?}");
            assert_eq!(&*tokens[0].surface, text);
            assert!(!tokens[0].is_known);
        }
        let tokens = analyzer.tokenize("第十かい通常国会で説明する。");
        assert!(tokens.iter().any(|t| &*t.surface == "かい"));
        assert!(tokens.iter().any(|t| &*t.surface == "通常国会"));
        assert!(!tokens.iter().any(|t| &*t.surface == "かい通"));
        let tokens = analyzer.tokenize("同時代人が話す。");
        assert_eq!(&*tokens[0].surface, "同時代");
        assert_eq!(&*tokens[1].surface, "人");
        assert!(!tokens[0].pos.starts_with("名詞,固有名詞"));
        let tokens = analyzer.tokenize("TVアニメ版を比べる。");
        assert_eq!(&*tokens[0].surface, "TVアニメ");
        assert_eq!(&*tokens[0].pos, "名詞,一般,*,*");
        assert_eq!(&*tokens[1].surface, "版");
    }
}

#[test]
#[ignore = "配布辞書が必要"]
fn test_distributed_technical_and_sports_terms_keep_common_pos() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (word, reading, pronunciation, pos) in [
            (
                "クライアント",
                "クライアント",
                "クライアント",
                "名詞,一般,*,*",
            ),
            (
                "通信プロトコル",
                "ツウシンプロトコル",
                "ツーシンプロトコル",
                "名詞,一般,*,*",
            ),
            (
                "エンコード",
                "エンコード",
                "エンコード",
                "名詞,サ変接続,*,*",
            ),
            (
                "バンタム級",
                "バンタムキュウ",
                "バンタムキュー",
                "名詞,一般,*,*",
            ),
            (
                "総合格闘技",
                "ソウゴウカクトウギ",
                "ソーゴーカクトーギ",
                "名詞,一般,*,*",
            ),
            ("ミーム", "ミーム", "ミーム", "名詞,一般,*,*"),
            ("参考人", "サンコウニン", "サンコーニン", "名詞,一般,*,*"),
            (
                "住民投票",
                "ジュウミントウヒョウ",
                "ジューミントーヒョー",
                "名詞,サ変接続,*,*",
            ),
            (
                "二重行政",
                "ニジュウギョウセイ",
                "ニジューギョーセイ",
                "名詞,一般,*,*",
            ),
            (
                "期日前投票所",
                "キジツゼントウヒョウジョ",
                "キジツゼントーヒョージョ",
                "名詞,一般,*,*",
            ),
        ] {
            let text = format!("{word}を調べる。");
            let tokens = analyzer.tokenize(&text);
            assert_eq!(&*tokens[0].surface, word, "{name}: {tokens:?}");
            assert_eq!(&*tokens[0].reading, reading, "{name}: {tokens:?}");
            assert_eq!(
                &*tokens[0].pronunciation, pronunciation,
                "{name}: {tokens:?}"
            );
            assert_eq!(&*tokens[0].pos, pos, "{name}: {tokens:?}");
            assert!(tokens[0].is_known);
            assert_eq!(&*tokens[1].surface, "を");
            assert!(tokens[1].pos.starts_with("助詞"));
            for token in tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        let text = "必要じゃない方を選ぶ。";
        let tokens = analyzer.tokenize(text);
        assert!(!tokens.iter().any(|t| &*t.surface == "じゃない方"));
        assert!(tokens.iter().any(|t| &*t.surface == "ない"));
        assert!(tokens.iter().any(|t| &*t.surface == "方"));
    }
}

#[test]
#[ignore = "配布辞書（dict/*.hsd）を使う。cargo test -- --ignored distributed で実行"]
fn test_distributed_common_vocabulary_readings_and_pos() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (word, reading, pronunciation, pos) in [
            ("共通点", "キョウツウテン", "キョーツーテン", "名詞,一般"),
            ("管理職", "カンリショク", "カンリショク", "名詞,一般"),
            ("日系人", "ニッケイジン", "ニッケイジン", "名詞,一般"),
            ("アレルゲン", "アレルゲン", "アレルゲン", "名詞,一般"),
            ("感作", "カンサ", "カンサ", "名詞,サ変接続"),
            ("負", "フ", "フ", "名詞,一般"),
            ("コミュ力", "コミュリョク", "コミュリョク", "名詞,一般"),
            ("修飾語", "シュウショクゴ", "シューショクゴ", "名詞,一般"),
            (
                "集団浅慮",
                "シュウダンセンリョ",
                "シューダンセンリョ",
                "名詞,一般",
            ),
            ("受取人", "ウケトリニン", "ウケトリニン", "名詞,一般"),
            (
                "スキルアップ",
                "スキルアップ",
                "スキルアップ",
                "名詞,サ変接続",
            ),
            (
                "インスパイア",
                "インスパイア",
                "インスパイア",
                "名詞,サ変接続",
            ),
            (
                "ブレイクダウン",
                "ブレイクダウン",
                "ブレイクダウン",
                "名詞,サ変接続",
            ),
        ] {
            let text = format!("{word}を調べる。");
            let tokens = analyzer.tokenize(&text);
            let token = &tokens[0];
            assert_eq!(&*token.surface, word, "{name}: {tokens:?}");
            assert!(token.pos.starts_with(pos), "{name}: {tokens:?}");
            assert_eq!(&*token.reading, reading, "{name}: {tokens:?}");
            assert_eq!(&*token.pronunciation, pronunciation, "{name}: {tokens:?}");
            assert_eq!(&*token.base_form, word);
            assert!(token.is_known);
            assert_eq!(&*tokens[1].surface, "を");
            assert!(tokens[1].pos.starts_with("助詞"));
            for token in tokens {
                assert_eq!(&text[token.start..token.end], &*token.surface);
            }
        }
        for (text, compound) in [
            ("チーム内に掲示する。", "チーム内"),
            ("手段の目的化を防ごう。", "手段の目的化"),
            ("解決方法を選ぶ。", "解決方法"),
            ("どうしたらいいのかを尋ねた。", "どうしたらいいの"),
            ("彼女たちは先に帰った。", "彼女たち"),
        ] {
            let tokens = analyzer.tokenize(text);
            assert!(
                !tokens.iter().any(|t| &*t.surface == compound),
                "{name}: {tokens:?}"
            );
            assert!(tokens.iter().any(|t| t.pos.starts_with("助詞")));
        }
        let tokens = analyzer.tokenize("チーム学習の方法を変える。");
        assert_eq!(
            [&*tokens[0].surface, &*tokens[1].surface],
            ["チーム", "学習"]
        );
        assert_eq!(&*tokens[1].reading, "ガクシュウ");
        assert_eq!(&*tokens[1].pronunciation, "ガクシュー");
        let tokens = analyzer.tokenize("負の数を扱う。");
        assert_eq!(&*tokens[0].surface, "負");
        assert_eq!(&*tokens[0].reading, "フ");
        assert_eq!(&*tokens[1].surface, "の");
        assert!(tokens[1].pos.starts_with("助詞"));
        let tokens = analyzer.tokenize("勝負に負けた。");
        let verb = tokens.iter().find(|t| &*t.surface == "負け").unwrap();
        assert_eq!(&*verb.base_form, "負ける");
        assert_eq!(&*verb.reading, "マケ");
        assert!(verb.pos.starts_with("動詞"));
        for (text, end, reading) in [
            ("お題を決める。", 6, "オダイ"),
            ("お題目を唱える。", 9, "オダイモク"),
        ] {
            let tokens = analyzer.tokenize(text);
            let actual: String = tokens
                .iter()
                .filter(|t| t.end <= end)
                .map(|t| &*t.reading)
                .collect();
            assert_eq!(actual, reading, "{name}: {tokens:?}");
        }
        for text in ["夏目漱石の作品を読む。", "徳川家康の生涯を調べる。"] {
            let tokens = analyzer.tokenize(text);
            assert!(
                tokens[0].pos.starts_with("名詞,固有名詞,人名"),
                "{name}: {tokens:?}"
            );
        }
    }
}

/// `hasami tokenize` に標準入力を渡して (終了コードが 0 か, 標準出力, 標準エラー) を返す
#[cfg(feature = "cli")]
fn run_cli_tokenize(
    dict: &std::path::Path,
    args: &[&str],
    input: &[u8],
) -> (bool, Vec<u8>, String) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_hasami"))
        .arg("tokenize")
        .arg("--dict")
        .arg(dict)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let input = input.to_vec();
    // 出力を読みながら書く（パイプが詰まらないように別スレッドで書く）
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    (
        output.status.success(),
        output.stdout,
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[cfg(feature = "cli")]
#[test]
fn test_cli_tokenize_stdin_matches_line_by_line_analysis() {
    let tmp = std::env::temp_dir().join(format!("hasami_cli_stdin_{}.hsd", std::process::id()));
    write_hsd(&test_builder(), &tmp);
    let mut analyzer = Analyzer::load(&tmp).unwrap();

    // 空行・空白だけの行・CRLF・1MB を超える長い行・並列に分かれる量の行・末尾に改行の無い行
    let mut input = String::from("\n  \t\r\n私は猫です\r\n");
    for i in 0..30_000 {
        input.push_str(&format!("東京都に住んでいる人が多い{i}\n"));
    }
    input.push_str(&"東京都に住む".repeat(60_000));
    input.push_str("\n東京に住む人\n私は猫です");

    let expected_mecab: String = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| format_mecab(&analyzer.tokenize(l)))
        .collect();
    let expected_wakachi: String = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| format_wakachi(&analyzer.tokenize(l)) + "\n")
        .collect();
    for threads in ["1", "4"] {
        let (ok, out, err) = run_cli_tokenize(&tmp, &["-j", threads], input.as_bytes());
        assert!(ok, "{err}");
        assert!(out == expected_mecab.as_bytes(), "mecab -j {threads}");
        let (ok, out, err) = run_cli_tokenize(
            &tmp,
            &["-j", threads, "--format", "wakachi"],
            input.as_bytes(),
        );
        assert!(ok, "{err}");
        assert!(out == expected_wakachi.as_bytes(), "wakachi -j {threads}");
    }

    // 壊れた UTF-8 の行の手前までは出力し、エラーで終わる
    let mut broken = "私は猫です\n東京都\n".as_bytes().to_vec();
    broken.extend_from_slice(&[0xFF, b'\n']);
    broken.extend_from_slice("猫\n".as_bytes());
    let (ok, out, err) = run_cli_tokenize(&tmp, &["-j", "1"], &broken);
    assert!(!ok);
    assert!(err.contains("valid UTF-8"), "{err}");
    let expected: String = ["私は猫です", "東京都"]
        .iter()
        .map(|l| format_mecab(&analyzer.tokenize(l)))
        .collect();
    assert_eq!(String::from_utf8(out).unwrap(), expected);
    std::fs::remove_file(&tmp).unwrap();
}

#[cfg(feature = "cli")]
#[test]
fn test_cli_tokenize_accepts_empty_and_newline_terminated_input() {
    let tmp = std::env::temp_dir().join(format!("hasami_cli_empty_{}.hsd", std::process::id()));
    write_hsd(&test_builder(), &tmp);

    for threads in ["1", "4"] {
        let (ok, out, err) = run_cli_tokenize(&tmp, &["-j", threads], b"");
        assert!(ok, "空入力、-j {threads}: {err}");
        assert!(out.is_empty());

        let (ok, out, err) = run_cli_tokenize(&tmp, &["-j", threads], "私は猫です\n".as_bytes());
        assert!(ok, "改行で終わる入力、-j {threads}: {err}");
        assert!(!out.is_empty());
    }

    std::fs::remove_file(&tmp).unwrap();
}

#[test]
#[ignore = "配布辞書を dict/ に用意して実行する"]
fn test_distributed_compound_noun_pronunciation_keeps_long_vowels() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("dict")
            .join(format!("{name}.hsd"));
        let mut analyzer = Analyzer::load(&path).unwrap();
        for (surface, reading, pronunciation) in [
            ("初登場", "ハツトウジョウ", "ハツトージョー"),
            (
                "匿名流動型犯罪グループ",
                "トクメイリュウドウガタハンザイグループ",
                "トクメイリュードーガタハンザイグループ",
            ),
            ("透磁率", "トウジリツ", "トージリツ"),
        ] {
            let text = format!("{surface}の情報を確認する。");
            let tokens = analyzer.try_tokenize(&text).unwrap();
            let word = &tokens[0];
            assert_eq!(&*word.surface, surface, "{name}: {text}");
            assert_eq!(&*word.base_form, surface);
            assert_eq!(&*word.reading, reading);
            assert_eq!(&*word.pronunciation, pronunciation);
            assert!(word.is_known && word.pos.starts_with("名詞,"));
            assert_eq!((word.start, word.end), (0, surface.len()));
            assert_eq!(&*tokens[1].surface, "の");
        }
        for (surface, pronunciation) in [("思う", "オモウ"), ("迷う", "マヨウ")] {
            let tokens = analyzer.try_tokenize(surface).unwrap();
            assert_eq!(tokens.len(), 1);
            assert_eq!(&*tokens[0].pronunciation, pronunciation);
        }
    }
}

#[test]
#[ignore = "配布辞書を dict/ に用意して実行する"]
fn test_distributed_modern_terms_preserve_grammar_and_ascii_runs() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("dict")
            .join(format!("{name}.hsd"));
        let mut analyzer = Analyzer::load(&path).unwrap();
        for (surface, base, reading, pos) in [
            ("BUDDiiS", "BUDDiiS", "バディーズ", "名詞,固有名詞,一般,*"),
            ("ICEx", "ICEx", "アイス", "名詞,固有名詞,一般,*"),
            ("Lienel", "Lienel", "リエネル", "名詞,固有名詞,一般,*"),
            ("ABEMA", "ABEMA", "アベマ", "名詞,固有名詞,一般,*"),
            ("Abema", "ABEMA", "アベマ", "名詞,固有名詞,一般,*"),
            ("閉区間", "閉区間", "ヘイクカン", "名詞,一般,*,*"),
        ] {
            let text = format!("{surface}の情報を確認する。");
            let tokens = analyzer.try_tokenize(&text).unwrap();
            assert_eq!(&*tokens[0].surface, surface, "{name}: {text}");
            assert_eq!(&*tokens[0].base_form, base);
            assert_eq!(&*tokens[0].reading, reading);
            assert_eq!(&*tokens[0].pronunciation, reading);
            assert_eq!(&*tokens[0].pos, pos);
            assert!(tokens[0].is_known);
            assert_eq!((tokens[0].start, tokens[0].end), (0, surface.len()));
            assert_eq!(&*tokens[1].surface, "の");
        }
        let tokens = analyzer.try_tokenize("パラメトライズされた関数。").unwrap();
        assert_eq!(&*tokens[0].surface, "パラメトライズ");
        assert_eq!(&*tokens[0].pos, "名詞,サ変接続,*,*");
        assert_eq!(&*tokens[1].surface, "さ");
        assert!(tokens[1].pos.starts_with("動詞,"));

        let tokens = analyzer.try_tokenize("とはいえ条件を確認する。").unwrap();
        assert_eq!(&*tokens[0].surface, "とはいえ");
        assert_eq!(&*tokens[0].pos, "接続詞,*,*,*");
        assert_eq!(&*tokens[0].reading, "トハイエ");
        assert_eq!(&*tokens[0].pronunciation, "トワイエ");

        for text in ["ABEMAX", "XABEMA", "Abemas", "ICExamples", "BUDDiiSValue"] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            assert_eq!(tokens.len(), 1, "{name}: {text}");
            assert_eq!(&*tokens[0].surface, text);
            assert!(!tokens[0].is_known, "{name}: {text}");
            assert_eq!((tokens[0].start, tokens[0].end), (0, text.len()));
        }
    }
}

#[test]
#[ignore = "配布辞書を dict/ に用意して実行する"]
fn test_distributed_reading_repairs_preserve_particles_and_punctuation() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        let tokens = analyzer.tokenize("地車囃子を練習する。");
        assert_eq!(&*tokens[0].surface, "地車囃子", "{name}");
        assert_eq!(&*tokens[0].pos, "名詞,一般,*,*");
        assert_eq!(&*tokens[0].reading, "ダンジリバヤシ");
        assert_eq!(&*tokens[0].pronunciation, "ダンジリバヤシ");
        assert!(tokens[0].is_known);
        assert_eq!(&*tokens[1].surface, "を");

        for (surface, base, reading) in [
            ("Bellator", "Bellator", "ベラトール"),
            ("BELLATOR", "Bellator", "ベラトール"),
            ("VOCALOID", "VOCALOID", "ボーカロイド"),
            ("COIAS", "COIAS", "コイアス"),
        ] {
            let text = format!("{surface}の情報を確認する。");
            let tokens = analyzer.tokenize(&text);
            assert_eq!(&*tokens[0].surface, surface, "{name}");
            assert_eq!(&*tokens[0].base_form, base);
            assert_eq!(&*tokens[0].reading, reading);
            assert_eq!(&*tokens[0].pronunciation, reading);
            assert!(tokens[0].is_known);
            assert_eq!(&*tokens[1].surface, "の");
        }
        for text in ["Bellators", "BELLATORValue", "VOCALOIDEngine", "COIASValue"] {
            let tokens = analyzer.tokenize(text);
            assert_eq!(tokens.len(), 1, "{name}: {text}");
            assert_eq!(&*tokens[0].surface, text);
            assert!(!tokens[0].is_known);
        }

        let tokens = analyzer.tokenize("はじまり、道は続く。");
        assert_eq!(&*tokens[0].surface, "はじまり", "{name}");
        assert_eq!(&*tokens[1].surface, "、");
        assert_eq!(&*tokens[1].pos, "記号,読点,*,*");
        assert_eq!(tokens[0].end, tokens[1].start);

        let tokens = analyzer.tokenize("遺憾の意を表明した。");
        assert_eq!(
            tokens
                .iter()
                .take(5)
                .map(|t| &*t.surface)
                .collect::<Vec<_>>(),
            ["遺憾", "の", "意", "を", "表明"],
            "{name}"
        );
        assert_eq!(&*tokens[1].pos, "助詞,連体化,*,*");
        assert_eq!(&*tokens[3].pos, "助詞,格助詞,一般,*");

        for (year, bad_reading) in [
            ("1936年", "センキュウヒャクサンジュウロクネ"),
            ("1937年", "センキュウヒャクサンジュウナナネ"),
        ] {
            let text = format!("{year}の図面。");
            let tokens = analyzer.tokenize(&text);
            assert!(tokens.iter().all(|t| &*t.reading != bad_reading), "{name}");
            let reading: String = tokens
                .iter()
                .take_while(|t| t.end <= year.len())
                .map(|t| &*t.reading)
                .collect();
            assert!(reading.ends_with("ネン"), "{name}: {reading}");
        }
    }
}

#[test]
#[ignore = "配布辞書を dict/ に用意して実行する"]
fn test_distributed_prose_repairs_preserve_compounds_and_function_words() {
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = load_distributed_dict(name);
        for (surface, reading, pronunciation, pos) in [
            (
                "スキルセット",
                "スキルセット",
                "スキルセット",
                "名詞,一般,*,*",
            ),
            (
                "メンターシップ",
                "メンターシップ",
                "メンターシップ",
                "名詞,一般,*,*",
            ),
            (
                "インクルージョン",
                "インクルージョン",
                "インクルージョン",
                "名詞,一般,*,*",
            ),
            (
                "根本原因",
                "コンポンゲンイン",
                "コンポンゲンイン",
                "名詞,一般,*,*",
            ),
            (
                "必要十分",
                "ヒツヨウジュウブン",
                "ヒツヨージューブン",
                "名詞,形容動詞語幹,*,*",
            ),
        ] {
            let text = format!("{surface}の確認。");
            let tokens = analyzer.tokenize(&text);
            assert_eq!(&*tokens[0].surface, surface, "{name}: {text}");
            assert_eq!(&*tokens[0].reading, reading);
            assert_eq!(&*tokens[0].pronunciation, pronunciation);
            assert_eq!(&*tokens[0].pos, pos);
            assert!(tokens[0].is_known);
            assert_eq!(&*tokens[1].surface, "の");
        }
        for text in ["必要十分な条件。", "必要十分である。", "必要十分です。"]
        {
            let tokens = analyzer.tokenize(text);
            assert_eq!(&*tokens[0].surface, "必要十分", "{name}: {text}");
            assert_eq!(&*tokens[0].pronunciation, "ヒツヨージューブン");
        }
        for text in ["これは普通の箱だ。", "それはひどい仕打ちだ。"] {
            let tokens = analyzer.tokenize(text);
            let particle = tokens.iter().find(|token| &*token.surface == "は").unwrap();
            assert_eq!(&*particle.pos, "助詞,係助詞,*,*", "{name}: {text}");
            assert_eq!(&*particle.pronunciation, "ワ");
            assert!(
                tokens
                    .iter()
                    .all(|token| !token.pos.starts_with("名詞,固有名詞"))
            );
        }
        let tokens = analyzer.tokenize("事前連絡を済ませた。");
        assert_eq!(&*tokens[0].surface, "事前", "{name}");
        assert_eq!(&*tokens[0].pronunciation, "ジゼン");
        assert_eq!(&*tokens[1].surface, "連絡");

        let tokens = analyzer.tokenize("じゃあまたね。");
        assert_eq!(&*tokens[0].surface, "じゃあ", "{name}");
        assert_eq!(&*tokens[0].pronunciation, "ジャー");
        assert_eq!(&*tokens[1].surface, "また");
        let particle = tokens.iter().find(|token| &*token.surface == "ね").unwrap();
        assert!(particle.pos.starts_with("助詞,"), "{name}");

        let tokens = analyzer.tokenize("根本さんに電話する。");
        assert_eq!(&*tokens[0].surface, "根本", "{name}");
        assert_eq!(&*tokens[0].reading, "ネモト");

        let tokens = analyzer.tokenize("沈黙は金と教わった。");
        assert_eq!(&*tokens[0].surface, "沈黙", "{name}");
        assert_eq!(&*tokens[1].surface, "は");
        assert_eq!(&*tokens[1].pronunciation, "ワ");
        assert_eq!(&*tokens[2].reading, "キン");

        let tokens = analyzer.tokenize("netkeibaの情報。");
        assert_eq!(&*tokens[0].surface, "netkeiba", "{name}");
        assert_eq!(&*tokens[0].reading, "ネットケイバ");
        assert!(tokens[0].is_known);
        let tokens = analyzer.tokenize("netkeibaValue");
        assert_eq!(tokens.len(), 1, "{name}");
        assert_eq!(&*tokens[0].surface, "netkeibaValue");
        assert!(!tokens[0].is_known);
    }
}
