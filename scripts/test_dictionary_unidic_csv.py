"""UniDic の変換先に、指定したディレクトリの CSV だけが入ることを確かめる。"""

import csv
import runpy
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


class UniDicCsvTests(unittest.TestCase):
    """UniDic の変換対象と入出力ファイルの保護を検査する。"""

    def test_input_replaced_after_listing(self):
        """一覧取得時とファイルが変わっても、開いた入力を保護する。"""
        script = Path(__file__).with_name("convert-unidic-csv.py")
        convert = runpy.run_path(str(script))["convert_file"]
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "words.csv"
            path.write_bytes(b"old\n")
            old = path.stat()
            path.rename(path.with_suffix(".old"))
            path.write_bytes(b"new\n")
            with self.assertRaisesRegex(SystemExit, "入力 CSV"):
                convert(str(path), str(path), {(old.st_dev, old.st_ino)})
            self.assertEqual(path.read_bytes(), b"new\n")

    def test_input_files_survive_overlapping_paths(self):
        """同じディレクトリと別の入力へのハードリンクを拒む。"""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "in"
            source.mkdir()
            output = root / "out"
            output.mkdir()
            first, second = source / "a.csv", source / "b.csv"
            first.write_bytes(b"first\n")
            second.write_bytes(b"second\n")
            (output / first.name).hardlink_to(second)
            for target in [source, output]:
                with self.subTest(target=target):
                    result = subprocess.run(
                        [
                            sys.executable,
                            Path(__file__).with_name("convert-unidic-csv.py"),
                            source,
                            target,
                        ],
                        check=False,
                        capture_output=True,
                    )
                    self.assertNotEqual(result.returncode, 0)
                    self.assertEqual(first.read_bytes(), b"first\n")
                    self.assertEqual(second.read_bytes(), b"second\n")

    def test_directory_name_is_literal(self):
        """角括弧はディレクトリ名の一部として扱い、既存の出力は置き換える。"""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "辞書[新版]"
            sibling = root / "辞書新"
            output = root / "out"
            output.mkdir()
            (output / "words.csv").write_bytes(b"x" * 512)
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
