"""インストール済みの wheel だけで推奨辞書を取得し、解析できることを確かめる。"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import unittest
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from importlib.metadata import metadata
from pathlib import Path
from unittest.mock import patch

import hasami


def run_dict(*args):
    return subprocess.check_output(
        [sys.executable, "-m", "hasami", "dict", *args], encoding="utf-8", timeout=30
    )


class WheelTests(unittest.TestCase):
    def test_pypi_description(self):
        package = metadata("hasami-nlp")
        self.assertEqual(
            package["Description-Content-Type"].split(";")[0], "text/markdown"
        )
        self.assertIn("python -m hasami dict download", package.get_payload())

    def test_download_and_analyze(self):
        with tempfile.TemporaryDirectory() as tmp:
            mirror = Path(tmp) / "mirror"
            mirror.mkdir()
            (mirror / "words.csv").write_text(
                "猫,0,0,0,名詞,一般,*,*,*,*,猫,ネコ,ネコ\n", encoding="utf-8"
            )
            builder = hasami.DictBuilder()
            builder.add_csv_dir(str(mirror))
            source = mirror / "ipadic.hsd"
            builder.build(str(source))
            recommended = "ipadic-neologd-sudachi.hsd"
            for name in ("ipadic-neologd.hsd", recommended):
                shutil.copyfile(source, mirror / name)
            run_dict("manifest", mirror, "--output", mirror / "dictionaries.json")

            data = Path(tmp) / "data"
            env = {
                "HASAMI_DATA_DIR": str(data),
                "HASAMI_DICT": "",
                "NO_PROXY": "127.0.0.1",
            }
            handler = partial(SimpleHTTPRequestHandler, directory=str(mirror))
            with (
                patch.dict(os.environ, env),
                ThreadingHTTPServer(("127.0.0.1", 0), handler) as server,
            ):
                with self.assertRaisesRegex(
                    FileNotFoundError, "python -m hasami dict download"
                ):
                    hasami.Analyzer()

                worker = threading.Thread(target=server.serve_forever)
                worker.start()
                try:
                    url = f"http://127.0.0.1:{server.server_port}"
                    result = json.loads(
                        run_dict("download", "--base-url", url, "--json")
                    )
                finally:
                    server.shutdown()
                    worker.join()

                self.assertEqual([item["status"] for item in result], ["downloaded"])
                self.assertEqual(Path(run_dict("path").strip()), data / recommended)
                self.assertEqual(hasami.Analyzer().tokenize("猫")[0].reading, "ネコ")

                os.environ["HASAMI_DICT"] = str(source)
                self.assertEqual(Path(run_dict("path").strip()), source)
                self.assertEqual(hasami.Analyzer().wakachi("猫"), "猫")
                os.environ["HASAMI_DICT"] = str(data / "missing.hsd")
                with self.assertRaises(FileNotFoundError):
                    hasami.Analyzer()
                self.assertEqual(
                    hasami.Analyzer(dict_path=str(source)).wakachi("猫"), "猫"
                )


if __name__ == "__main__":
    unittest.main()
