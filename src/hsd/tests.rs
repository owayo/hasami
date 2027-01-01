//! v6 形式の往復・再現性・検証のテスト

use super::container::{self, SectionId};
use super::meta::{self, Meta, PosScheme};
use super::{DictError, Dictionary, WriteOptions};
use crate::analyzer::Analyzer;
use crate::dict::{ConnectionMatrix, DictBuilder, DictEntry, UnkEntry};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// テストごとに別の一時ディレクトリ
fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "hasami-v4-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[allow(clippy::too_many_arguments)]
fn entry(
    surface: &str,
    left_id: u16,
    right_id: u16,
    cost: i16,
    pos: &str,
    conj: (&str, &str),
    base: &str,
    reading: &str,
    pron: &str,
) -> DictEntry {
    DictEntry {
        surface: surface.into(),
        left_id,
        right_id,
        cost,
        pos: pos.into(),
        conj_type: conj.0.into(),
        conj_form: conj.1.into(),
        base_form: base.into(),
        reading: reading.into(),
        pronunciation: pron.into(),
    }
}

/// 活用・原形・発音の違い、同じ表層形の複数候補、接頭辞で終わるキー、長いキーを含む辞書
fn sample_entries() -> Vec<DictEntry> {
    let none = ("*", "*");
    vec![
        entry(
            "東京",
            1,
            1,
            3000,
            "名詞,固有名詞,地域,一般",
            none,
            "東京",
            "トウキョウ",
            "トーキョー",
        ),
        entry(
            "東",
            1,
            1,
            4000,
            "名詞,一般,*,*",
            none,
            "東",
            "ヒガシ",
            "ヒガシ",
        ),
        entry(
            "東京都",
            1,
            1,
            2000,
            "名詞,固有名詞,地域,一般",
            none,
            "東京都",
            "トウキョウト",
            "トーキョート",
        ),
        entry(
            "示し",
            2,
            2,
            3500,
            "動詞,自立,*,*",
            ("五段・サ行", "連用形"),
            "示す",
            "シメシ",
            "シメシ",
        ),
        entry(
            "示す",
            2,
            2,
            3500,
            "動詞,自立,*,*",
            ("五段・サ行", "基本形"),
            "示す",
            "シメス",
            "シメス",
        ),
        entry(
            "金",
            1,
            1,
            3000,
            "名詞,一般,*,*",
            none,
            "金",
            "キン",
            "キン",
        ),
        entry(
            "金",
            3,
            3,
            3500,
            "名詞,固有名詞,人名,姓",
            none,
            "金",
            "カネ",
            "カネ",
        ),
        entry(
            "金",
            1,
            1,
            2500,
            "名詞,一般,*,*",
            none,
            "金",
            "カネ",
            "カネ",
        ),
        entry(
            "Siemens",
            1,
            1,
            3000,
            "名詞,固有名詞,組織,*",
            none,
            "Siemens",
            "シーメンス",
            "シーメンス",
        ),
        entry(
            "ひらがな",
            1,
            1,
            3000,
            "名詞,一般,*,*",
            none,
            "ひらがな",
            "",
            "",
        ),
        entry(
            "𠮷野家",
            1,
            1,
            3000,
            "名詞,固有名詞,組織,*",
            none,
            "𠮷野家",
            "ヨシノヤ",
            "ヨシノヤ",
        ),
        entry(
            "とても長い表層形を持つ語がここにあって末尾圧縮の長さが百二十八バイトを超えるようにしてある",
            1,
            1,
            3000,
            "名詞,一般,*,*",
            none,
            "とても長い表層形を持つ語がここにあって末尾圧縮の長さが百二十八バイトを超えるようにしてある",
            "トテモナガイ",
            "トテモナガイ",
        ),
    ]
}

fn sample_builder() -> DictBuilder {
    let mut builder = DictBuilder::new();
    builder.set_matrix(ConnectionMatrix::zeros(4, 4));
    for e in sample_entries() {
        builder.add_entry(e);
    }
    builder
}

/// エントリの比較用のキー（表層形のバイト順、同じ表層形の中は元の順）
fn describe(e: &DictEntry) -> String {
    format!(
        "{},{},{},{},{},{},{},{},{},{}",
        e.surface,
        e.left_id,
        e.right_id,
        e.cost,
        e.pos,
        e.conj_type,
        e.conj_form,
        e.base_form,
        e.reading,
        e.pronunciation
    )
}

fn expected_order(entries: &[DictEntry]) -> Vec<String> {
    let mut sorted: Vec<&DictEntry> = entries.iter().collect();
    sorted.sort_by(|a, b| a.surface.as_bytes().cmp(b.surface.as_bytes()));
    sorted.into_iter().map(describe).collect()
}

fn all_entries(dict: &Dictionary) -> Vec<String> {
    let mut out = Vec::new();
    dict.for_each_entry(|e| {
        out.push(describe(&e));
        Ok(())
    })
    .unwrap();
    out
}

#[test]
fn entries_roundtrip_in_memory() {
    let dict = sample_builder().build().unwrap();
    assert_eq!(all_entries(&dict), expected_order(&sample_entries()));
    assert_eq!(dict.entry_count(), sample_entries().len());
    dict.verify().unwrap();
}

#[test]
fn lookup_returns_every_prefix_and_group() {
    let dict = sample_builder().build().unwrap();
    let hits = dict.lookup("東京都庁").unwrap();
    let ends: Vec<usize> = hits.iter().map(|(end, _)| *end).collect();
    assert_eq!(ends, ["東".len(), "東京".len(), "東京都".len()]);
    let kin = dict.lookup("金曜").unwrap();
    assert_eq!(kin.len(), 1);
    // 同じ表層形の候補は元の順に並ぶ
    let readings: Vec<&str> = kin[0].1.iter().map(|e| &*e.reading).collect();
    assert_eq!(readings, ["キン", "カネ", "カネ"]);
    assert!(dict.lookup("大阪").unwrap().is_empty());
}

/// 一覧とコールバックが、複数候補を持つ語を含めて同じ表層形を一度ずつ返す。
#[test]
fn surfaces_are_deduplicated_and_in_byte_order() {
    let mut expected: Vec<String> = sample_entries()
        .iter()
        .map(|e| e.surface.to_string())
        .collect();
    expected.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    expected.dedup();
    // 同じ表層形の 3 件は 1 つの群になる
    assert!(expected.len() < sample_entries().len());

    let dict = sample_builder().build().unwrap();
    assert_eq!(dict.surfaces().unwrap(), expected);
    let mut visited = Vec::new();
    let count = dict
        .for_each_surface(|key| visited.push(key.to_owned()))
        .unwrap();
    visited.sort_unstable();
    assert_eq!(count, expected.len());
    assert_eq!(visited, expected);
    assert_eq!(dict.verify().unwrap().groups, expected.len());

    // mmap で読んだ辞書でも同じ（末尾圧縮に入る長いキーと BMP 外の字を含む）
    let dir = temp_dir();
    let path = dir.join("surfaces.hsd");
    let builder = sample_builder();
    builder
        .write_hsd(&path, &builder.write_options(), |_, _| {})
        .unwrap();
    let dict = Dictionary::load(&path).unwrap();
    assert_eq!(dict.surfaces().unwrap(), expected);
    assert_eq!(dict.verify().unwrap().groups, expected.len());
}

#[test]
fn file_roundtrip_keeps_metadata() {
    let dir = temp_dir();
    let path = dir.join("sample.hsd");
    let builder = sample_builder();
    let mut meta = Meta::new("sample", PosScheme::Unidic);
    meta.set(meta::KEY_SOURCES, "test@1").unwrap();
    let stats = builder
        .write_hsd(
            &path,
            &WriteOptions {
                meta,
                prune_dominated: false,
            },
            |_, _| {},
        )
        .unwrap();
    assert_eq!(stats.entries, sample_entries().len());
    assert_eq!(stats.bytes, std::fs::metadata(&path).unwrap().len());

    let dict = Dictionary::load(&path).unwrap();
    assert_eq!(dict.meta().name(), "sample");
    assert_eq!(dict.meta().pos_scheme(), PosScheme::Unidic);
    assert_eq!(dict.meta().get(meta::KEY_SOURCES), Some("test@1"));
    assert_eq!(dict.meta().get(meta::KEY_PRUNED_DOMINATED), Some("false"));
    assert_eq!(
        dict.meta().get(meta::KEY_HASAMI_VERSION),
        Some(env!("CARGO_PKG_VERSION"))
    );
    assert!(!dict.is_pruned());
    assert_eq!(all_entries(&dict), expected_order(&sample_entries()));
    // 一時ファイルは残らない
    let leftovers: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(leftovers.len(), 1, "{leftovers:?}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn line_breaks_in_dictionary_names_prevent_creating_or_replacing_a_file() {
    let dir = temp_dir();
    let path = dir.join("sample.hsd");
    let builder = sample_builder();
    let mut opts = builder.write_options();
    opts.meta.set(meta::KEY_SOURCES, "test@1").unwrap();
    builder.write_hsd(&path, &opts, |_, _| {}).unwrap();
    let original = std::fs::read(&path).unwrap();

    for name in ["foo\nbar", "foo\rbar", "foo\nextra=value"] {
        opts.meta = Meta::new(name, PosScheme::Ipadic);
        for output in [&path, &dir.join("new.hsd")] {
            let error = builder.write_hsd(output, &opts, |_, _| {}).unwrap_err();
            assert!(matches!(error, DictError::Invalid(_)), "{error}");
        }
    }
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    assert_eq!(std::fs::read(&path).unwrap(), original);
    let dict = Dictionary::load(&path).unwrap();
    assert_eq!(dict.meta().get(meta::KEY_SOURCES), Some("test@1"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_existing_temporary_file_and_destination_are_not_overwritten() {
    let dir = temp_dir();
    let path = dir.join("sample.hsd");
    let temporary = dir.join(format!(".sample.hsd.tmp-{}", std::process::id()));
    std::fs::write(&path, b"existing dictionary").unwrap();
    std::fs::write(&temporary, b"another writer's temporary file").unwrap();

    let builder = sample_builder();
    let error = builder
        .write_hsd(&path, &builder.write_options(), |_, _| {})
        .unwrap_err();
    assert!(matches!(
        error,
        DictError::Io(ref source) if source.kind() == std::io::ErrorKind::AlreadyExists
    ));
    assert_eq!(std::fs::read(&path).unwrap(), b"existing dictionary");
    assert_eq!(
        std::fs::read(&temporary).unwrap(),
        b"another writer's temporary file"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_failed_replacement_preserves_the_destination_and_removes_its_temporary_file() {
    let dir = temp_dir();
    let path = dir.join("sample.hsd");
    std::fs::create_dir(&path).unwrap();
    let sentinel = path.join("keep.txt");
    std::fs::write(&sentinel, b"existing contents").unwrap();

    let builder = sample_builder();
    assert!(
        builder
            .write_hsd(&path, &builder.write_options(), |_, _| {})
            .is_err()
    );
    assert_eq!(std::fs::read(&sentinel).unwrap(), b"existing contents");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn same_input_gives_identical_bytes() {
    let dir = temp_dir();
    let (a, b) = (dir.join("a.hsd"), dir.join("b.hsd"));
    let builder = sample_builder();
    let opts = builder.write_options();
    builder.write_hsd(&a, &opts, |_, _| {}).unwrap();
    sample_builder().write_hsd(&b, &opts, |_, _| {}).unwrap();
    assert_eq!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn tokens_expose_conjugation_and_base_form() {
    let mut analyzer = Analyzer::from_dict(sample_builder().build().unwrap());
    let tokens = analyzer.tokenize("示し");
    assert_eq!(tokens.len(), 1);
    let t = &tokens[0];
    assert_eq!(&*t.conj_type, "五段・サ行");
    assert_eq!(&*t.conj_form, "連用形");
    assert_eq!(&*t.base_form, "示す");
    assert_eq!(&*t.reading, "シメシ");

    // 活用しない語は空文字列、発音は読みと別に持てる
    let tokens = analyzer.tokenize("東京");
    assert_eq!(&*tokens[0].conj_type, "");
    assert_eq!(&*tokens[0].conj_form, "");
    assert_eq!(&*tokens[0].pronunciation, "トーキョー");

    // 未知語
    let tokens = analyzer.tokenize("ABC");
    assert!(!tokens[0].is_known);
    assert_eq!(&*tokens[0].conj_type, "");
}

#[test]
fn empty_and_missing_conjugation_become_asterisk() {
    let mut builder = DictBuilder::new();
    builder.add_entry(DictEntry {
        surface: "猫".into(),
        pos: "名詞,一般,*,*".into(),
        base_form: "猫".into(),
        ..Default::default()
    });
    let dict = builder.build().unwrap();
    let hits = dict.lookup("猫").unwrap();
    assert_eq!(&*hits[0].1[0].conj_type, "*");
    assert_eq!(&*hits[0].1[0].conj_form, "*");
}

fn token_readings(analyzer: &mut Analyzer, text: &str) -> Vec<String> {
    analyzer
        .tokenize(text)
        .iter()
        .map(|t| format!("{}/{}/{}/{}", t.surface, t.pos, t.reading, t.pronunciation))
        .collect()
}

#[test]
fn prune_dominated_keeps_the_best_path() {
    let mut builder = DictBuilder::new();
    let mut matrix = ConnectionMatrix::zeros(3, 3);
    // 右文脈 1 → 左文脈 2 を安くして、候補の選び方に接続コストが効くようにする
    matrix.costs[2 * 3 + 1] = -500;
    builder.set_matrix(matrix);
    let none = ("*", "*");
    let kin = entry(
        "金",
        1,
        1,
        3000,
        "名詞,一般,*,*",
        none,
        "金",
        "キン",
        "キン",
    );
    for e in [
        // 活用なしの空文字列は「*」と同じ。コストが高いので先に登録しても除かれる
        DictEntry {
            cost: 4000,
            conj_type: "".into(),
            conj_form: "".into(),
            ..kin.clone()
        },
        kin.clone(),
        // 読みが違えばコストが高くても残る
        entry(
            "金",
            1,
            1,
            3500,
            "名詞,一般,*,*",
            none,
            "金",
            "カネ",
            "カネ",
        ),
        // 同コストの別読みも残る
        entry(
            "金",
            1,
            1,
            3000,
            "名詞,一般,*,*",
            none,
            "金",
            "コン",
            "コン",
        ),
        // 完全に重複する後続の「キン」は除かれる
        kin,
        // 文脈 ID が違う → 残る
        entry(
            "金",
            2,
            2,
            3100,
            "名詞,固有名詞,人名,姓",
            none,
            "金",
            "キム",
            "キム",
        ),
        entry(
            "曜日",
            2,
            2,
            2000,
            "名詞,一般,*,*",
            none,
            "曜日",
            "ヨウビ",
            "ヨウビ",
        ),
        entry(
            "金曜",
            1,
            1,
            9000,
            "名詞,一般,*,*",
            none,
            "金曜",
            "キンヨウ",
            "キンヨウ",
        ),
    ] {
        builder.add_entry(e);
    }
    let plain = builder.build_with(&builder.write_options()).unwrap();
    let mut opts = builder.write_options();
    opts.prune_dominated = true;
    let pruned = builder.build_with(&opts).unwrap();
    assert!(pruned.is_pruned());
    assert_eq!(pruned.entry_count(), plain.entry_count() - 2);
    let hits = pruned.lookup("金").unwrap();
    let kin: Vec<_> = hits[0].1.iter().map(|e| (&*e.reading, e.cost)).collect();
    assert_eq!(
        kin,
        [
            ("キン", 3000),
            ("カネ", 3500),
            ("コン", 3000),
            ("キム", 3100),
        ]
    );

    let mut a = Analyzer::from_dict(plain);
    let mut b = Analyzer::from_dict(pruned);
    for text in ["金", "金曜日", "金金", "曜日金", "金曜日の金"] {
        assert_eq!(
            token_readings(&mut a, text),
            token_readings(&mut b, text),
            "{text}"
        );
    }
}

#[test]
fn prune_dominated_requires_matching_context_ids_and_all_features() {
    let verb = entry(
        "帰る",
        1,
        1,
        1000,
        "動詞,自立,*,*",
        ("五段・ラ行", "基本形"),
        "帰る",
        "カエル",
        "カエル",
    );
    // 先頭と一項目だけ違う候補を同コストで並べる。
    let mut entries = vec![verb; 9];
    entries[1].left_id = 2;
    entries[2].right_id = 2;
    entries[3].pos = "動詞,非自立,*,*".into();
    entries[4].conj_type = "一段".into();
    entries[5].conj_form = "連体形".into();
    entries[6].base_form = "かえる".into();
    entries[7].reading = "カヘル".into();
    entries[8].pronunciation = "カーエル".into();

    let mut builder = DictBuilder::new();
    for e in &entries {
        builder.add_entry(e.clone());
    }
    let mut opts = builder.write_options();
    opts.prune_dominated = true;
    let pruned = builder.build_with(&opts).unwrap();
    assert_eq!(all_entries(&pruned), expected_order(&entries));
}

#[test]
fn prune_dominated_keeps_contextual_readings() {
    let word =
        |s, id, cost, pos, reading, pron| entry(s, id, id, cost, pos, ("*", "*"), s, reading, pron);
    // 「フウ」は最良パスに選ばれなくても、文脈による読みの補正で辞書から引き直す。
    for (id, cost) in [(0, 5000), (0, 0), (1, 5000)] {
        let mut builder = DictBuilder::new();
        builder.add_entry(word("こんな", 0, 0, "連体詞,*,*,*", "コンナ", "コンナ"));
        builder.add_entry(word("風", 0, 0, "名詞,一般,*,*", "カゼ", "カゼ"));
        builder.add_entry(word("風", id, cost, "名詞,接尾,一般,*", "フウ", "フー"));
        builder.add_entry(word("に", 0, 0, "助詞,格助詞,一般,*", "ニ", "ニ"));

        for prune_dominated in [false, true] {
            let mut opts = builder.write_options();
            opts.prune_dominated = prune_dominated;
            let mut analyzer = Analyzer::from_dict(builder.build_with(&opts).unwrap());
            assert_eq!(
                token_readings(&mut analyzer, "こんな風に"),
                [
                    "こんな/連体詞,*,*,*/コンナ/コンナ",
                    "風/名詞,接尾,一般,*/フウ/フー",
                    "に/助詞,格助詞,一般,*/ニ/ニ",
                ],
                "id={id} cost={cost} prune_dominated={prune_dominated}"
            );
            assert_eq!(
                token_readings(&mut analyzer, "風"),
                ["風/名詞,一般,*,*/カゼ/カゼ"]
            );
        }
    }
}

#[test]
fn pruned_dictionary_cannot_be_edited() {
    let dir = temp_dir();
    let path = dir.join("final.hsd");
    let builder = sample_builder();
    let mut opts = builder.write_options();
    opts.prune_dominated = true;
    builder.write_hsd(&path, &opts, |_, _| {}).unwrap();
    let err = DictBuilder::new().load_hsd(&path).unwrap_err();
    assert!(matches!(err, DictError::Invalid(_)));
    assert!(err.to_string().contains("--prune-dominated"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn matrix_is_read_in_the_transposed_orientation() {
    // 正方でない行列: left_id は 3 種類、right_id は 2 種類
    let mut matrix = ConnectionMatrix::zeros(3, 2);
    // 前の語の right_id 1 → 次の語の left_id 2 のコスト
    matrix.costs[2 * 2 + 1] = 777;
    let mut builder = DictBuilder::new();
    builder.set_matrix(matrix.clone());
    builder.add_entry(entry(
        "a",
        2,
        1,
        0,
        "名詞,一般,*,*",
        ("*", "*"),
        "a",
        "エー",
        "エー",
    ));
    let dict = builder.build().unwrap();
    assert_eq!(dict.matrix_dims(), (3, 2));
    let back = dict.connection_matrix().unwrap();
    assert_eq!(back.costs, matrix.costs);
    assert_eq!(back.cost(1, 2), Some(777));
}

#[test]
fn connection_costs_decide_the_segmentation() {
    // 「東京都」を 1 語で持つが、接続コストで「東京」+「都」を選ばせる
    let mut matrix = ConnectionMatrix::zeros(4, 4);
    // right 1 (東京) → left 2 (都) を大きく下げる
    matrix.costs[2 * 4 + 1] = -5000;
    let mut builder = DictBuilder::new();
    builder.set_matrix(matrix);
    let none = ("*", "*");
    builder.add_entry(entry(
        "東京",
        1,
        1,
        3000,
        "名詞,固有名詞,地域,一般",
        none,
        "東京",
        "トウキョウ",
        "トウキョウ",
    ));
    builder.add_entry(entry(
        "都",
        2,
        2,
        3000,
        "名詞,接尾,地域,*",
        none,
        "都",
        "ト",
        "ト",
    ));
    builder.add_entry(entry(
        "東京都",
        3,
        3,
        2000,
        "名詞,固有名詞,地域,一般",
        none,
        "東京都",
        "トウキョウト",
        "トウキョウト",
    ));
    let mut analyzer = Analyzer::from_dict(builder.build().unwrap());
    let surfaces: Vec<String> = analyzer
        .tokenize("東京都")
        .iter()
        .map(|t| t.surface.to_string())
        .collect();
    assert_eq!(surfaces, ["東京", "都"]);
}

#[test]
fn dictionary_without_matrix_uses_a_zero_matrix() {
    let dir = temp_dir();
    let path = dir.join("nomatrix.hsd");
    let mut builder = DictBuilder::new();
    builder.add_entry(entry(
        "猫",
        5,
        7,
        100,
        "名詞,一般,*,*",
        ("*", "*"),
        "猫",
        "ネコ",
        "ネコ",
    ));
    builder
        .write_hsd(&path, &builder.write_options(), |_, _| {})
        .unwrap();
    let dict = Dictionary::load(&path).unwrap();
    assert_eq!(dict.matrix_dims(), (6, 8));
    assert_eq!(dict.meta().get(meta::KEY_ZERO_MATRIX), Some("true"));
    assert!(dict.connection_matrix().is_none());

    // 取り込んだ後に、もっと大きな ID のエントリを足しても書き出せる
    let mut merged = DictBuilder::new();
    merged.load_hsd(&path).unwrap();
    merged.add_entry(entry(
        "犬",
        20,
        30,
        100,
        "名詞,一般,*,*",
        ("*", "*"),
        "犬",
        "イヌ",
        "イヌ",
    ));
    let dict = merged.build().unwrap();
    assert_eq!(dict.matrix_dims(), (21, 31));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn unknown_words_use_templates_or_defaults() {
    // unk.def が無い文字種は既定の品詞・コスト
    let mut analyzer = Analyzer::from_dict(sample_builder().build().unwrap());
    let tokens = analyzer.tokenize("XYZ");
    assert_eq!(&*tokens[0].pos, "名詞,固有名詞,組織,*");

    // unk.def のテンプレートがあればそれを使う
    let mut builder = sample_builder();
    let mut unk = std::collections::HashMap::new();
    unk.insert(
        "ALPHA".to_string(),
        vec![UnkEntry {
            char_class: "ALPHA".into(),
            left_id: 1,
            right_id: 1,
            cost: 1000,
            pos: "名詞,一般,*,*".into(),
        }],
    );
    builder.set_unk_entries(unk);
    let mut analyzer = Analyzer::from_dict(builder.build().unwrap());
    let tokens = analyzer.tokenize("XYZ");
    assert_eq!(&*tokens[0].pos, "名詞,一般,*,*");
    assert_eq!(tokens[0].word_cost, 1000);
}

#[test]
fn import_keeps_char_definitions_and_unknown_templates() {
    let dir = temp_dir();
    let char_def = dir.join("char.def");
    std::fs::write(
        &char_def,
        "DEFAULT 0 1 0\nALPHA 1 1 0\nKANJI 0 0 2\nKATAKANA 1 1 2\n0x0041..0x005A ALPHA\n0x4E00..0x9FFF KANJI\n0x30A1..0x30FF KATAKANA\n",
    )
    .unwrap();
    let unk_def = dir.join("unk.def");
    std::fs::write(
        &unk_def,
        "ALPHA,1,1,4000,名詞,固有名詞,組織,*\nKANJI,1,1,7000,名詞,一般,*,*\n",
    )
    .unwrap();
    let mut builder = sample_builder();
    builder.load_char_def(&char_def).unwrap();
    builder.load_unk(&unk_def).unwrap();
    let path = dir.join("with-defs.hsd");
    builder
        .write_hsd(&path, &builder.write_options(), |_, _| {})
        .unwrap();

    let dict = Dictionary::load(&path).unwrap();
    let classifier = dict.char_classifier();
    assert_eq!(classifier.ranges.len(), 3);
    assert!(classifier.get_class("KATAKANA").unwrap().invoke);
    let unk = dict.unk_entries();
    assert_eq!(unk["ALPHA"][0].cost, 4000);
    assert_eq!(unk["KANJI"][0].pos, "名詞,一般,*,*");

    // repair・merge で取り込んでも失われない（v3 は文字範囲を落としていた）
    let mut again = DictBuilder::new();
    again.load_hsd(&path).unwrap();
    let dict2 = again.build().unwrap();
    assert_eq!(dict2.char_classifier().ranges, classifier.ranges);
    assert_eq!(dict2.unk_entries()["ALPHA"].len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn char_type_index_matches_the_classifier() {
    use crate::char_class::type_index;
    // 範囲の重なり・開始位置の重複・BMP 外の範囲を含む char.def
    let dir = temp_dir();
    let char_def = dir.join("char.def");
    std::fs::write(
        &char_def,
        "DEFAULT 0 1 0\nSPACE 0 1 0\nKANJI 0 0 2\nSYMBOL 1 1 0\nALPHA 1 1 0\nKANJINUMERIC 1 1 0\n\
         GREEK 1 1 0\n0x0020 SPACE\n0x0021..0x002F SYMBOL\n0x0041..0x005A ALPHA\n\
         0x0391..0x03C9 GREEK\n0x3000..0x303F SYMBOL\n0x3007 KANJINUMERIC\n0x4E00..0x9FFF KANJI\n\
         0x4E00 KANJINUMERIC\n0x4E8C KANJINUMERIC\n0xFF00..0xFFEF SYMBOL\n0x20000..0x2A6DF KANJI\n",
    )
    .unwrap();
    let mut builder = sample_builder();
    builder.load_char_def(&char_def).unwrap();
    let dict = builder.build().unwrap();
    let classifier = dict.char_classifier();
    let samples = (0..=0xFFFFu32)
        .step_by(7)
        .chain([
            0x3007, 0x4E00, 0x4E8C, 0x10000, 0x1F600, 0x20000, 0x20BB7, 0x2A6DF, 0x10FFFF,
        ])
        .filter_map(char::from_u32);
    for c in samples {
        assert_eq!(
            dict.char_type_index(c) as usize,
            type_index(classifier.classify_char(c)),
            "U+{:04X}",
            c as u32
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn build_rejects_invalid_input() {
    // エントリなし
    assert!(matches!(
        DictBuilder::new().build(),
        Err(DictError::Invalid(_))
    ));
    // 空の表層形
    let mut b = DictBuilder::new();
    b.add_entry(DictEntry::default());
    assert!(matches!(b.build(), Err(DictError::Invalid(_))));
    // 行列の範囲外の文脈 ID
    let mut b = DictBuilder::new();
    b.set_matrix(ConnectionMatrix::zeros(2, 2));
    b.add_entry(entry(
        "猫",
        2,
        0,
        0,
        "名詞,一般,*,*",
        ("*", "*"),
        "猫",
        "ネコ",
        "ネコ",
    ));
    let err = b.build().unwrap_err();
    assert!(
        err.to_string().contains("outside the connection matrix"),
        "{err}"
    );
}

// --- 壊れたファイル ---

fn sample_bytes() -> Vec<u8> {
    sample_bytes_with_mode(true)
}

fn sample_bytes_with_mode(symmetric: bool) -> Vec<u8> {
    let dir = temp_dir();
    let path = dir.join("s.hsd");
    let mut builder = sample_builder();
    if !symmetric {
        builder.add_entry(entry(
            "非対称語",
            1,
            2,
            77,
            "名詞,一般,*,*",
            ("*", "*"),
            "非対称語",
            "ヒタイショウゴ",
            "ヒタイショーゴ",
        ));
    }
    builder
        .write_hsd(&path, &builder.write_options(), |_, _| {})
        .unwrap();
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    bytes
}

fn section_range(bytes: &[u8], id: SectionId) -> std::ops::Range<usize> {
    let layout = container::parse(bytes).unwrap();
    let r = layout.get(id);
    r.offset..r.end()
}

/// `bytes` を、64 バイト境界から `offset` バイトずらした位置に写した `'static` のスライス
/// （実行ファイルに埋め込んだ辞書の代わり。テストのあいだ使うので leak する）
fn leak_at(bytes: &[u8], offset: usize) -> &'static [u8] {
    let words = vec![0u64; (64 + offset + bytes.len()).div_ceil(8)];
    let buf: &'static mut [u8] = bytemuck::cast_slice_mut(Box::leak(words.into_boxed_slice()));
    // 先頭は 8 バイト境界なので、64 バイト境界までの詰め物は 8 の倍数
    let start = (64 - buf.as_ptr().addr() % 64) % 64 + offset;
    let placed = &mut buf[start..start + bytes.len()];
    placed.copy_from_slice(bytes);
    assert_eq!(placed.as_ptr().addr() % 64, offset % 64);
    placed
}

/// 複製して読む `from_bytes` と、複製せずに参照して読む `from_static`（壊れたバイト列の扱いは同じ）
type Loader = fn(&[u8]) -> Result<Dictionary, DictError>;

fn loaders() -> [(&'static str, Loader); 2] {
    [
        ("from_bytes", Dictionary::from_bytes),
        ("from_static", |bytes| {
            Dictionary::from_static(leak_at(bytes, 0))
        }),
    ]
}

/// トークンの全フィールド
fn token_fields(tokens: &[crate::lattice::Token]) -> Vec<String> {
    tokens.iter().map(|t| format!("{t:?}")).collect()
}

#[test]
fn rejects_other_versions_and_files() {
    let bytes = sample_bytes();
    let mut v3 = bytes.clone();
    v3[8..12].copy_from_slice(&3u32.to_le_bytes());
    for (name, load) in loaders() {
        let err = load(&v3).err().unwrap();
        assert!(matches!(err, DictError::UnsupportedVersion(3)), "{name}");
        assert!(err.to_string().contains("build-dict.sh"), "{name}");

        assert!(matches!(load(b"hello"), Err(DictError::NotHsd)), "{name}");
        assert!(matches!(load(b""), Err(DictError::NotHsd)), "{name}");
        assert!(
            matches!(load(&bytes[..bytes.len() - 1]), Err(DictError::Corrupt(_))),
            "{name}"
        );
    }
}

#[test]
fn unknown_templates_must_form_a_nonempty_in_bounds_range() {
    let bytes = sample_bytes();
    let bucket = section_range(&bytes, SectionId::UnkBuckets).start;
    let count = section_range(&bytes, SectionId::UnkTemplates).len()
        / std::mem::size_of::<super::records::UnkTemplate>();
    let last = u32::try_from(count - 1).unwrap();
    for (name, load) in loaders() {
        // 末尾ちょうどまでの参照は有効。別の文字種と範囲を共有してもよい。
        for (start, len) in [(last, 1u16), (0, 0), (last, 2), (u32::MAX, 1)] {
            let mut data = bytes.clone();
            data[bucket..bucket + 4].copy_from_slice(&start.to_le_bytes());
            data[bucket + 4..bucket + 6].copy_from_slice(&len.to_le_bytes());
            let result = load(&data);
            if start == last && len == 1 {
                result.unwrap();
            } else {
                assert!(
                    matches!(result, Err(DictError::Corrupt(_))),
                    "{name}: {start}+{len}"
                );
            }
        }
    }
}

#[test]
fn detects_broken_references() {
    for symmetric in [true, false] {
        let bytes = sample_bytes_with_mode(symmetric);
        let entry_width = if symmetric { 4 } else { 6 };
        for (name, load) in loaders() {
            // 素性レコードのオフセットを範囲外にする → 解析時にエラー（panic しない）
            let mut bad = bytes.clone();
            let offsets = section_range(&bad, SectionId::FeatureOffsets);
            for chunk in bad[offsets].chunks_mut(4) {
                chunk.copy_from_slice(&u32::MAX.to_le_bytes());
            }
            let dict = load(&bad).unwrap();
            let mut analyzer = Analyzer::from_dict(dict);
            assert!(
                matches!(analyzer.try_tokenize("東京"), Err(DictError::Corrupt(_))),
                "{name}"
            );
            assert!(
                matches!(
                    analyzer.contextual_reading_spans("東京"),
                    Err(DictError::Corrupt(_))
                ),
                "{name}"
            );
            assert!(analyzer.dictionary().verify().is_err(), "{name}");
            assert!(
                analyzer.contextual_reading_spans("").unwrap().is_empty(),
                "{name}"
            );

            // 群の最後の印を消す → 群が隣と混ざるので verify で見つかる
            let mut bad = bytes.clone();
            let entries = section_range(&bad, SectionId::Entries);
            for rec in bad[entries].chunks_exact_mut(entry_width) {
                rec[1] &= 0x7F;
            }
            let dict = load(&bad).unwrap();
            assert!(dict.verify().is_err(), "{name}");
            assert!(matches!(dict.lookup("東京"), Err(DictError::Corrupt(_))));
            assert!(matches!(
                dict.cheapest_exact("東京", |_| true),
                Err(DictError::Corrupt(_))
            ));
            assert!(matches!(
                dict.for_each_entry(|_| Ok(())),
                Err(DictError::Corrupt(_))
            ));
            assert!(crate::dict::write_lexicon_csv(&dict, std::io::sink()).is_err());
            // 最後の群が配列の外まで続く → 解析時にエラー
            let mut analyzer = Analyzer::from_dict(dict);
            assert!(analyzer.try_tokenize("𠮷野家").is_err(), "{name}");
            assert!(
                analyzer.contextual_reading_spans("𠮷野家").is_err(),
                "{name}"
            );
            assert!(
                analyzer.contextual_reading_spans("").unwrap().is_empty(),
                "{name}"
            );

            // 文脈 ID を行列の外にする → 解析時にエラー
            let mut bad = bytes.clone();
            let entries = section_range(&bad, SectionId::Entries);
            for rec in bad[entries].chunks_exact_mut(entry_width) {
                let target = if symmetric { 0 } else { 2 };
                let old = u16::from_le_bytes(rec[target..target + 2].try_into().unwrap());
                let value = 999 | if symmetric { old & 0x8000 } else { 0 };
                rec[target..target + 2].copy_from_slice(&value.to_le_bytes());
            }
            let mut analyzer = Analyzer::from_dict(load(&bad).unwrap());
            assert!(
                matches!(analyzer.try_tokenize("東京"), Err(DictError::Corrupt(_))),
                "{name}"
            );

            assert!(
                matches!(
                    analyzer.contextual_reading_spans("東京"),
                    Err(DictError::Corrupt(_))
                ),
                "{name}"
            );

            // FEATURE_OFFSETS の件数がエントリと合わない → ロード時にエラー
            let layout = container::parse(&bytes).unwrap();
            let r = layout.get(SectionId::FeatureOffsets);
            let entry_at = (0..SectionId::ALL.len())
                .map(|i| container::HEADER_LEN + i * container::SECTION_ENTRY_LEN)
                .find(|&at| {
                    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
                        == SectionId::FeatureOffsets as u32
                })
                .unwrap();
            let mut bad = bytes.clone();
            bad[entry_at + 16..entry_at + 24].copy_from_slice(&((r.len - 4) as u64).to_le_bytes());
            assert!(matches!(load(&bad), Err(DictError::Corrupt(_))), "{name}");
        }
    }
}

#[test]
fn from_static_reads_the_bytes_in_place() {
    let bytes = sample_bytes();
    let copied = Dictionary::from_bytes(&bytes).unwrap();
    let mut copied = Analyzer::from_dict(copied);
    let texts = [
        "東京都に住む",
        "金曜日の示し",
        "𠮷野家とSiemens",
        "ひらがなABC",
    ];
    // 64 バイト境界（include_hsd! の置き方）と、8 バイト境界だが 64 の倍数でない位置（求めるのは 8）
    for offset in [0, 8, 40] {
        let embedded = leak_at(&bytes, offset);
        let dict = Dictionary::from_static(embedded).unwrap();
        assert_eq!(dict.byte_len(), embedded.len());
        assert_eq!(
            all_entries(&dict),
            all_entries(copied.dictionary()),
            "{offset}"
        );
        dict.verify().unwrap();

        // 解析で引くセクションは、渡したバイト列の中をそのまま指す（複製していない）
        let view = dict.view();
        let entries = section_range(embedded, SectionId::Entries);
        assert_eq!(
            view.entries.as_ptr().cast::<u8>(),
            embedded[entries].as_ptr()
        );
        let matrix = section_range(embedded, SectionId::Matrix);
        assert_eq!(
            view.matrix.as_ptr().cast::<u8>(),
            embedded[matrix.start + 8..].as_ptr()
        );

        let mut analyzer = Analyzer::from_dict(dict);
        for text in texts {
            assert_eq!(
                token_fields(&analyzer.tokenize(text)),
                token_fields(&copied.tokenize(text)),
                "{text}"
            );
        }
    }

    // from_bytes は同じバイト列を複製する
    let embedded = leak_at(&bytes, 0);
    let dict = Dictionary::from_bytes(embedded).unwrap();
    let entries = section_range(embedded, SectionId::Entries);
    assert_ne!(
        dict.view().entries.as_ptr().cast::<u8>(),
        embedded[entries].as_ptr()
    );
}

#[test]
fn from_static_rejects_bytes_off_the_boundary() {
    let bytes = sample_bytes();
    for offset in [1, 2, 4, 7, 12] {
        let embedded = leak_at(&bytes, offset);
        let err = Dictionary::from_static(embedded).unwrap_err();
        assert!(matches!(err, DictError::Invalid(_)), "{offset}: {err:?}");
        let message = err.to_string();
        assert!(
            message.contains("8-byte boundary")
                && message.contains(&format!("address % 8 = {}", offset % 8))
                && message.contains("include_hsd!"),
            "{message}"
        );
        // 複製する from_bytes なら同じバイト列を読める
        assert_eq!(
            Dictionary::from_bytes(embedded).unwrap().entry_count(),
            sample_entries().len()
        );
    }

    // 辞書でないバイト列は、境界より先にそれを知らせる
    assert!(matches!(
        Dictionary::from_static(leak_at(b"not a dictionary", 1)),
        Err(DictError::NotHsd)
    ));
    assert!(matches!(
        Dictionary::from_static(&[]),
        Err(DictError::NotHsd)
    ));
    let mut v3 = bytes.clone();
    v3[8..12].copy_from_slice(&3u32.to_le_bytes());
    assert!(matches!(
        Dictionary::from_static(leak_at(&v3, 3)),
        Err(DictError::UnsupportedVersion(3))
    ));
    assert!(matches!(
        Dictionary::from_static(leak_at(&bytes[..bytes.len() - 1], 5)),
        Err(DictError::Corrupt(_))
    ));
}

#[test]
fn random_corruption_never_panics() {
    let bytes = sample_bytes();
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let body_start = section_range(&bytes, SectionId::Meta).start;
    for _ in 0..2000 {
        let mut bad = bytes.clone();
        for _ in 0..1 + next() % 4 {
            let at = body_start + (next() as usize) % (bad.len() - body_start);
            bad[at] ^= 1 << (next() % 8);
        }
        let Ok(dict) = Dictionary::from_bytes(&bad) else {
            continue;
        };
        let _ = dict.verify();
        let _ = dict.lookup("東京都");
        let _ = dict.for_each_entry(|_| Ok(()));
        let mut analyzer = Analyzer::from_dict(dict);
        for text in ["東京都に住む", "金曜日", "𠮷野家とSiemens", "ひらがな示し"]
        {
            let _ = analyzer.try_tokenize(text);
        }
    }
}

#[test]
fn token_cache_does_not_change_results_or_leak_between_dictionaries() {
    use crate::lattice::LatticeWorkspace;
    let a = sample_builder().build().unwrap();
    // 同じ表層形・同じエントリ番号で読みだけ違う辞書
    let mut other = DictBuilder::new();
    other.set_matrix(ConnectionMatrix::zeros(4, 4));
    for e in sample_entries() {
        other.add_entry(DictEntry {
            reading: format!("{}ベツ", e.reading).into(),
            pronunciation: format!("{}ベツ", e.pronunciation).into(),
            ..e
        });
    }
    let b = other.build().unwrap();
    let describe = |tokens: &[crate::lattice::Token]| -> Vec<String> {
        tokens
            .iter()
            .map(|t| {
                format!(
                    "{}/{}/{}/{}/{}",
                    t.surface, t.start, t.pos, t.reading, t.word_cost
                )
            })
            .collect()
    };
    let text = "東京都の示し金曜日𠮷野家";
    let mut fresh_a = LatticeWorkspace::new();
    let expected_a = describe(&fresh_a.tokenize(text, &a).unwrap());
    let mut fresh_b = LatticeWorkspace::new();
    let expected_b = describe(&fresh_b.tokenize(text, &b).unwrap());
    assert_ne!(expected_a, expected_b);

    // 1 つのワークスペースで辞書を交互に使っても、キャッシュが混ざらない
    let mut ws = LatticeWorkspace::new();
    for _ in 0..3 {
        assert_eq!(describe(&ws.tokenize(text, &a).unwrap()), expected_a);
        assert_eq!(describe(&ws.tokenize(text, &b).unwrap()), expected_b);
    }
    // 位置が違っても、キャッシュから作ったトークンの位置は入力どおり
    let tokens = ws.tokenize("金金", &a).unwrap();
    assert_eq!((tokens[0].start, tokens[1].start), (0, "金".len()));
}
