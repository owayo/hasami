# hasami-nlp

hasami は Rust 製の日本語形態素解析器です。Python から分かち書きや品詞、読み、発音を取得できます。

## インストールと辞書のダウンロード

**形態素解析には辞書（`.hsd`）が必要です。** PyPI のパッケージには辞書を同梱していません。
CPython 3.9 以上で、パッケージをインストールした後に同じ Python で辞書をダウンロードしてください。

```bash
python -m pip install hasami-nlp
python -m hasami dict download
python -m hasami dict path
```

`dict download` は同じバージョンの [GitHub Releases](https://github.com/owayo/hasami/releases) から推奨辞書
`ipadic-neologd-sudachi.hsd` を取得し、サイズと SHA-256 を検証して自動で配置します。
`dict path` で実際に使う辞書のパスを確認できます。Rust や別途の CLI のインストールは不要です。

## 使い方

```python
import hasami

analyzer = hasami.Analyzer()
print(analyzer.wakachi("東京都に住んでいる"))
for token in analyzer.tokenize("東京都に住んでいる"):
    print(token.surface, token.pos, token.reading)
```

辞書の保存先は通常、Linux・macOS では `~/.local/share/hasami/`、Windows では `%LOCALAPPDATA%\hasami\` です。
`HASAMI_DATA_DIR` を設定すると、ダウンロード先と検索先をまとめて変更できます。
`hasami.Analyzer()` は環境変数 `HASAMI_DICT` に指定したファイルを優先します。
手元の辞書を直接開くには `hasami.Analyzer("path/to/dictionary.hsd")` を使います。

軽量な辞書だけを取得する場合は `python -m hasami dict download ipadic` を実行してください。
辞書の一覧と配置状況は `python -m hasami dict list` で確認できます。

[Python API](https://github.com/owayo/hasami/blob/main/docs/python-api.ja.md) ·
[配布辞書と保存先](https://github.com/owayo/hasami/blob/main/docs/dictionaries.ja.md)
