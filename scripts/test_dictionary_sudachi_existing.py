"""Sudachi 変換で既存辞書の文字コードと重複判定の単位を確かめる。"""

import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

import convert_sudachi_raw as sudachi


class SudachiExistingTests(unittest.TestCase):
    """既存 CSV の読み方が Sudachi の変換結果に与える影響を検査する。"""

    def setUp(self):
        """名詞と記号を変換できる最小の IPAdic を用意する。"""
        workspace = tempfile.TemporaryDirectory()
        self.addCleanup(workspace.cleanup)
        self.root = Path(workspace.name)
        self.words = self.root / "existing" / "words.csv"
        self.words.parent.mkdir()
        for name in ("left-id.def", "right-id.def"):
            (self.root / name).write_text(
                "0 名詞,一般,*,*\n1 記号,一般,*,*\n", encoding="utf-8"
            )
        (self.root / "rewrite.def").write_text(
            "[left rewrite]\n* $1,$2,$3,$4\n", encoding="utf-8"
        )

    def check_remaining(self, lexicon, expected):
        """ファイル指定とディレクトリ指定で、同じ語だけが変換結果に残る。"""
        lex = self.root / "lex.csv"
        lex.write_text(
            "IndexForm,LeftId,RightId,Cost,Headword,POS1,POS2,POS3,POS4,POS5,POS6,"
            "ReadingForm,DictionaryForm\n" + lexicon,
            encoding="utf-8",
        )
        for path in (self.words, self.words.parent):
            for mode, surfaces in expected.items():
                with self.subTest(path=path.name, mode=mode):
                    args = SimpleNamespace(
                        lex=[lex],
                        ipadic_dir=self.root,
                        scope="content-symbol",
                        exclude_existing=[path],
                        dedup_key=mode,
                    )
                    out, _ = sudachi.convert(args, None)
                    self.assertEqual([entry[0] for entry in out], surfaces)

    def test_bom_and_row_order(self):
        """BOM の有無や先頭行によらず、指定したキーで一致する語だけが落ちる。"""
        cat = '"猫",0,0,10,名詞,一般,*,*,*,*,猫,ネコ,ネコ\n'
        dog = "犬,0,0,10,名詞,一般,*,*,*,*,犬,イヌ,イヌ\n"
        for encoding in ("utf-8", "utf-8-sig"):
            for rows in (cat + dog, dog + cat):
                with self.subTest(encoding=encoding, first=rows[0]):
                    self.words.write_text(rows, encoding=encoding)
                    self.check_remaining(
                        "猫,1,1,100,猫,名詞,普通名詞,一般,*,*,*,ネコ,\n"
                        "犬,1,1,100,犬,名詞,普通名詞,一般,*,*,*,イヌ,\n"
                        "犬,1,1,100,犬,名詞,普通名詞,一般,*,*,*,ケン,\n"
                        "猫,1,1,100,猫,記号,一般,*,*,*,*,ネコ,\n"
                        "亀,1,1,100,亀,名詞,普通名詞,一般,*,*,*,カメ,\n",
                        {
                            "surface": ["亀"],
                            "reading": ["犬", "亀"],
                            "pos-reading": ["犬", "猫", "亀"],
                        },
                    )

    def test_dash_in_surface_and_reading(self):
        """EUC-JP の A1 BD だけ JIS 側に直し、UTF-8 の U+2015 は区別する。"""
        for encoding, remaining in (("euc_jp", "\u2015"), ("utf-8", "\u2014")):
            with self.subTest(encoding=encoding):
                self.words.write_text(
                    "―,1,1,10,記号,一般,*,*,*,*,―,―,―\n", encoding=encoding
                )
                self.check_remaining(
                    "—,1,1,100,—,記号,一般,*,*,*,*,キゴウ,\n"
                    "―,1,1,100,―,記号,一般,*,*,*,*,キゴウ,\n",
                    {mode: [remaining] for mode in sudachi.DEDUP_KEYS},
                )

    def test_failed_decode_leaves_no_keys(self):
        """先頭の C2 A2 は UTF-8 で「¢」、EUC-JP で「蔵」。末尾で判定が決まる。"""
        prefix = b"\xc2\xa2,0,0,10,*,*,*,*,*,*,*,*,*\n" + b"\n" * 65536
        first = self.words.with_name("first.csv")
        first.write_text(
            "猫,0,0,10,名詞,一般,*,*,*,*,猫,ネコ,ネコ\n", encoding="utf-8-sig"
        )
        for tail, expected in ((b"\xa1\xbd", {"猫", "蔵"}), (b"\xff", {"猫"})):
            with self.subTest(tail=tail):
                self.words.write_bytes(prefix + tail)
                keys = sudachi.load_existing(
                    [self.words.parent], sudachi.DEDUP_KEYS["surface"]
                )
                self.assertEqual(keys, expected)


if __name__ == "__main__":
    unittest.main()
