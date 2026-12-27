"""IPAdic の準備で生成する CSV とメタデータの説明を実プロセスで照合する。"""

import csv
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

PREPARE = Path(__file__).resolve().with_name("prepare_ipadic.py")


def directory_bytes(directory: Path) -> dict[str, bytes]:
    return {path.name: path.read_bytes() for path in directory.iterdir()}


class DictionaryMetadataEncodingTests(unittest.TestCase):
    """EUC-JP の入力から UTF-8 の CSV と説明を生成する処理を検査する。"""

    def setUp(self):
        """公開情報に依存しない最小の合成IPAdicを用意する。"""
        self.workspace = tempfile.TemporaryDirectory(prefix="hasami-metadata-")
        self.addCleanup(self.workspace.cleanup)
        self.root = Path(self.workspace.name)
        self.source = self.root / "source"
        self.source.mkdir()
        (self.source / "char.def").write_text(
            "SYMBOL 1 1 0\nHIRAGANA 0 1 2\nALPHA 1 1 0\nNUMERIC 1 1 0\n0x00D0 SPACE\n",
            encoding="utf-8",
        )
        (self.source / "unk.def").write_text(
            "SYMBOL,5,5,4769,名詞,サ変接続,*,*,*,*,*\n", encoding="utf-8"
        )
        (self.source / "matrix.def").write_text("1 1\n0 0 0\n", encoding="utf-8")
        (self.source / "synthetic.csv").write_bytes(
            "％,0,0,1,名詞,接尾,助数詞,*,*,*,％,パーセント,パーセント\n"
            "〜,0,0,1,記号,一般,*,*,*,*,〜,カラ,カラ\n".encode("euc_jp")
        )

    def assert_source_rejected(self, out: Path):
        original = directory_bytes(self.source)
        result = subprocess.run(
            [sys.executable, PREPARE, self.source, out],
            capture_output=True,
            check=False,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(directory_bytes(self.source), original)
        self.assertIn(b"input and output directories must be different", result.stderr)

    def test_cli_rejects_source_as_output(self):
        """出力先が入力元なら、CSV と定義ファイルを削除する前に止まる。"""
        self.assert_source_rejected(self.source)

    def test_cli_rejects_alias_of_source_as_output(self):
        """別のパスで同じディレクトリを指定しても入力を保つ。"""
        if os.name == "nt":
            # Windows ではシンボリックリンクの作成権限を必要としない形で指定する。
            alias = self.source / ".." / self.source.name
        else:
            alias = self.root / "alias"
            alias.symlink_to(self.source, target_is_directory=True)
        self.assert_source_rejected(alias)

    def test_cli_reuses_separate_output_directory(self):
        """別の出力先を再利用すると古い CSV と定義ファイルが消え、同じ結果になる。"""
        original = directory_bytes(self.source)
        out = self.root / "output"
        command = [sys.executable, PREPARE, self.source, out]
        first = subprocess.run(command, capture_output=True, check=False)
        self.check_description(first)
        self.assertEqual(directory_bytes(self.source), original)
        generated = directory_bytes(out)
        self.assertEqual(set(generated), set(original) | {"units.csv", "variants.csv"})

        (out / "old.csv").touch()
        (out / "old.def").touch()
        second = subprocess.run(command, capture_output=True, check=False)
        self.check_description(second)
        self.assertEqual(directory_bytes(self.source), original)
        self.assertEqual(directory_bytes(out), generated)

    def test_cli_preserves_quoted_csv_fields(self):
        """品詞や表層形にカンマがあっても、別表記と単位の原形を正しい列に書く。"""
        (self.source / "synthetic.csv").write_bytes(
            '％,0,0,7,名詞,接尾,助数詞,"A,B",*,*,％,パーセント,パーセント\n'
            '〜,0,0,8,記号,一般,*,"A,B",*,*,〜,カラ,カラ\n'
            '〜,0,0,9,記号,一般,*,A,*,*,〜,カラ,カラ\n'
            '"あ,〜",0,0,10,記号,一般,*,*,*,*,あ,ア,ア\n'.encode("euc_jp")
        )
        out = self.root / "output"
        result = subprocess.run(
            [sys.executable, PREPARE, self.source, out], capture_output=True, check=False
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(
            (out / "variants.csv").read_text(encoding="utf-8"),
            '～,0,0,8,記号,一般,*,"A,B",*,*,～,カラ,カラ\n'
            "～,0,0,9,記号,一般,*,A,*,*,～,カラ,カラ\n"
            '"あ,～",0,0,10,記号,一般,*,*,*,*,あ,ア,ア\n',
        )
        with (out / "units.csv").open(encoding="utf-8", newline="") as file:
            percent = next(row for row in csv.reader(file) if row[0] == "%")
        self.assertEqual(
            percent,
            [
                "%", "0", "0", "7", "名詞", "接尾", "助数詞",
                "A,B", "*", "*", "%", "パーセント", "パーセント",
            ],
        )

    def check_description(self, result):
        """説明の生バイトをUTF-8で読み、日本語と一行の契約を照合する。

        Returns:
            照合した標準出力の生バイト。

        """
        self.assertEqual(result.returncode, 0, result.stderr)
        description = result.stdout.decode("utf-8", errors="strict")
        self.assertEqual(len(description.splitlines()), 1)
        self.assertIn("unk.def SYMBOL=記号,一般;", description)
        self.assertIn("1 CP932-side variants", description)
        self.assertIn("unit symbols as 名詞,接尾,助数詞", description)
        self.assertFalse(any(0x80 <= ord(c) <= 0x9F for c in description))
        return result.stdout

    def test_cli_description_is_utf8_regardless_of_inherited_stdout_encoding(self):
        """CP932・ASCII・UTF-8の環境から同じUTF-8の説明を得る。"""
        descriptions = []
        for encoding in ("cp932", "ascii", "utf-8"):
            with self.subTest(encoding=encoding):
                result = subprocess.run(
                    [
                        sys.executable,
                        str(PREPARE),
                        str(self.source),
                        str(self.root / encoding),
                    ],
                    env=dict(os.environ, PYTHONIOENCODING=encoding, PYTHONUTF8="0"),
                    capture_output=True,
                    check=False,
                )
                descriptions.append(self.check_description(result))
        self.assertTrue(all(item == descriptions[0] for item in descriptions))

    def test_bash_command_substitution_preserves_japanese_metadata(self):
        """ビルドと同じコマンド置換でも説明を文字化けさせない。"""
        bash = shutil.which("bash")
        self.assertIsNotNone(bash, "Git for Windows等のBashが必要")
        result = subprocess.run(
            [
                bash,
                "-euo",
                "pipefail",
                "-c",
                'patch=$("$1" "$2" "$3" "$4"); printf "%s\\n" "$patch"',
                "--",
                Path(sys.executable).as_posix(),
                PREPARE.as_posix(),
                self.source.as_posix(),
                (self.root / "bash-output").as_posix(),
            ],
            env=dict(os.environ, PYTHONIOENCODING="cp932", PYTHONUTF8="0"),
            capture_output=True,
            check=False,
        )
        self.check_description(result)


if __name__ == "__main__":
    unittest.main()
