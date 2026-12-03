#![cfg(feature = "analyzer")]

use hasami::Analyzer;

#[test]
#[ignore = "配布辞書が必要"]
fn distributed_ctrl_key_preserves_identifier_readings() {
    let dir = std::env::var("HASAMI_TEST_DICT_DIR")
        .unwrap_or_else(|_| format!("{}/dict", env!("CARGO_MANIFEST_DIR")));
    for name in ["ipadic-neologd", "ipadic-neologd-sudachi"] {
        let mut analyzer = Analyzer::load(format!("{dir}/{name}.hsd")).unwrap();
        for text in [
            "Ctrl",
            "右のCtrlキーを放す。",
            "Ctrl+K",
            "Ctrl＋Enter",
            "Ctrl タス K",
            "Ctrlタスエンターで送る。",
            "Ctrlを押す。",
            "Ctrlを離した。",
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            let token = tokens
                .iter()
                .find(|t| t.surface.as_ref() == "Ctrl")
                .unwrap();
            assert_eq!(&text[token.start..token.end], "Ctrl");
            assert_eq!(token.reading.as_ref(), "コントロール", "{name}: {text}");
            assert_eq!(token.pronunciation, token.reading);
        }
        for text in [
            "CtrlXyz",
            "KeyCtrl+K",
            "Ctrl2",
            "CTRL",
            "ctrl",
            "Ctrl_foo",
            "Altキー",
        ] {
            let tokens = analyzer.try_tokenize(text).unwrap();
            assert!(
                tokens.iter().all(|t| t.reading.as_ref() != "コントロール"),
                "{name}: {text}"
            );
        }
    }
}
