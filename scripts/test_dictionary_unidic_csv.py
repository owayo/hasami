"""UniDic の変換先に、指定したディレクトリの CSV だけが入ることを確かめる。"""

import csv
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


class UniDicCsvTests(unittest.TestCase):
    def test_directory_name_is_literal(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "辞書[新版]"
            sibling = root / "辞書新"
            output = root / "out"
            for directory, word in [(source, "入力"), (sibling, "別")]:
                directory.mkdir()
                row = [
                    word,
                    "1",
                    "2",
                    "3",
                    "名詞",
                    "普通名詞",
                    "*",
                    "*",
                    "*",
                    "*",
                    "ヨミ",
                    "原形",
                    "書字形",
                    "ハツオン",
                ]
                with (directory / "words.csv").open(
                    "w", encoding="utf-8", newline=""
                ) as f:
                    csv.writer(f).writerow(row)
            subprocess.run(
                [
                    sys.executable,
                    Path(__file__).with_name("convert-unidic-csv.py"),
                    source,
                    output,
                ],
                check=True,
                capture_output=True,
            )
            with (output / "words.csv").open(encoding="utf-8", newline="") as f:
                rows = list(csv.reader(f))
            self.assertEqual(
                rows,
                [
                    [
                        "入力",
                        "1",
                        "2",
                        "3",
                        "名詞",
                        "普通名詞",
                        "*",
                        "*",
                        "*",
                        "*",
                        "原形",
                        "ヨミ",
                        "ハツオン",
                    ]
                ],
            )
