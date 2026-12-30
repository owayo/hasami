# Dictionary repair

[日本語](dictionary-repair.ja.md) | English

Merged dictionaries can inherit upstream errors in readings, tags and word boundaries. `hasami repair` can correct, remove or reclassify entries, then add CSV data before rebuilding the trie once. See [local builds](dictionaries.md#local-builds) for the repairs used in each release dictionary. The example assumes access to the custom input CSVs.

```bash
hasami repair --dict dict/ipadic-neologd-sudachi.hsd \
    --output dict/repaired.hsd \
    --drop-invalid-context-ids \
    --drop-ortho-variants \
    --drop-numeral-misreadings \
    --drop-elongated-adjectives \
    --drop-glued-readings \
    --remove dict/user-remove/misreading-entries.csv \
    --remove dict/user-remove/foreign-names.csv \
    --drop-sentence-like-nouns dict/ipadic.hsd \
    --drop-quantity-nouns dict/ipadic.hsd \
    --demote-common-proper-nouns dict/ipadic.hsd \
    --merge dict/user/english-reading-fixes.csv
```

## Processing order

| Step or option | Effect |
| --- | --- |
| `--drop-invalid-context-ids` | Discard entries outside the connection matrix before they can supply pronunciations. Invalid IDs can produce artificially cheap connections. |
| Confirmed reading errors | Change ヅ to ズ for verified forms of 図形, 預け and 預ける. Require matching grammatical features, lemma and pronunciation. Retain cost and pronunciation. This runs even with `--no-pronunciation-repair`. |
| Pronunciation repair | For a pronunciation copied from the surface, borrow a valid pronunciation with the same surface and reading. Otherwise use the reading or clear a Latin-only value for later completion. Preserve punctuation. Skip with `--no-pronunciation-repair`. |
| `--drop-ortho-variants` | Remove noun variants that overshadow inflected words or function words, such as 高い read as 高位 and 学ぶ as 学部. Also remove single-character names that collide with pronouns. |
| `--drop-numeral-misreadings` | Remove proper names made entirely of kanji numerals, such as 十五 read as トウゴ. Keep ordinary forms such as 万一 and 八百万. |
| `--drop-elongated-adjectives` | Remove stretched adjective endings that consume the first character of the next word. |
| `--drop-glued-readings` | Remove kana names whose reading begins with the surface in katakana but continues with another reading. Preserve lengthening variants such as オッケ → オッケー. Skip kanji spellings. |
| `--remove <CSV>` | Match surface and reading, optionally restricting the original tag by its comma-separated prefix. |
| `--drop-sentence-like-nouns <IPAdic.hsd>` | Remove nouns that absorb grammatical phrases or complete sentences. |
| `--drop-quantity-nouns <IPAdic.hsd>` | Remove generic proper nouns consisting of a number and unit symbol. |
| `--demote-common-proper-nouns <IPAdic.hsd>` | Reclassify ordinary compounds using a reference dictionary with the same connection matrix. |
| `--merge <PATH>` | Add MeCab CSV entries after deletion and reclassification, so new entries are exempt from both. |

Rows in a removal file contain `surface,reading,part of speech,reason`. Older two- and three-column rows also work. Quote a tag such as `"名詞,固有名詞,人名"`. An empty tag matches any part of speech. Quote surfaces to preserve surrounding spaces or a leading `#`. Quoted reasons can span lines and do not affect matching. Diagnostics identify the starting line and include counts and examples of unmatched rows.

The private inputs under `dict/user-remove/` and `dict/user/` supply removals and additions. Dictionary CI follows main as specified in `scripts/dictionary-inputs.json`. Both `make dict-neologd` and `make dict-sudachi` finish with these repairs. To repair an existing distribution in place, `make dict-repair DICT=...` uses `dict/ipadic.hsd` as the reference without adding the user entries again.

Build, merge and repair reject invalid context IDs before constructing the trie. Build reads `matrix.def` first, so it can report the CSV line. For an older dictionary, repair it with `--drop-invalid-context-ids`.

### Pronunciation safeguards

For verbs and proper nouns, reject a proposed pronunciation if any healthy donor with that pronunciation is a particle or auxiliary. This prevents は and へ from inheriting ワ and エ and prevents a second repair from propagating a borrowed reading through another noun. Other non-function words can still share readings. To undo a previously incorrect repair, rebuild from CSV or an unrepaired intermediate file.

When composing pronunciations, prefer the longest component that still permits a complete segmentation. If equally long matches yield different pronunciations, leave the compound unchanged. For example, 小売 could produce コウリ or コーリ. In equal-length katakana strings, repair a corrupted ウ before ァ, ィ, ェ or ォ, as in ーェア → ウェア. Leave personal names and unrelated vowel lengths alone.

## Nouns that contain sentences or phrases

NEologd can register a complete title or slogan as one noun. This can hide negation, auxiliary verbs and sentence-final particles. Spelling variants can also turn ありません into a name for 有馬線. The filter analyzes nouns containing hiragana or sentence punctuation with standalone IPAdic. A matching reference entry with the same surface, tag and lemma is protected.

| Reason | Qualifying sequence | Examples |
| --- | --- | --- |
| predicate | Ends in a predicate, auxiliary or sentence-final particle | どうでしょう, 作りました, 辻褄を合わせる, 好きだ。 |
| conjugated-particle | Inflected word followed by a particle | じゃなくて, しながら |
| noun-particle | One content word and a final particle | 一緒に, あなたに, 人として |
| function-words | Grammatical sequence of particles, auxiliaries or dependent nouns | なのか, にも, ことも, ですか |
| interjection | One interjection | こんにちは。, おはよう。 |
| variant-word | Variant of an adverb, conjunction, adnominal or finite or imperative predicate | および, では, きっと, うまい |
| symbols-with-ender | Only symbols, ending in sentence punctuation | …。, ？？？ |

IPAdic can split names into implausible grammatical sequences. The filter checks conjugation, particle order and attachment. For example, ない normally follows an irrealis form and た follows a continuative form with the appropriate sound change. The filter restricts personal and place names to function-word sequences or endings with punctuation. For other non-proper nouns it considers only function words and interjections.

With terminal punctuation, sentences containing more than one content word are retained as possible titles, along with forms like モーニング娘。 and Yahoo!. Noun-final phrases and multi-content-word titles ending in particles are protected. See the [Japanese rule notes](dictionary-repair.ja.md#文や句の名詞の削除) for the full set of grammatical exceptions and examples.

The two release builds examined about 414,000 and 442,000 candidate nouns and removed 5,739 and 5,745 respectively.

| Reason | `ipadic-neologd.hsd` | `ipadic-neologd-sudachi.hsd` |
| --- | ---: | ---: |
| predicate | 4,495 | 4,496 |
| conjugated-particle | 859 | 859 |
| noun-particle | 169 | 169 |
| function-words | 23 | 28 |
| interjection | 19 | 19 |
| variant-word | 170 | 170 |
| symbols-with-ender | 4 | 4 |

## Numbers with units

For a generic proper noun such as 50%, 0.1℃ or 30℃, require a number (including decimal points and grouping separators) followed by an accepted unit symbol, and an IPAdic analysis consisting only of numeric and suffix nouns. Both dictionaries dropped 2,549 entries (1,545 ℃, 1,002 % and two ％). Personal and organization names such as 100%ORANGE and 4℃ remain. Latin units such as kg in 4kg are outside this rule.

## Reclassifying common nouns

Entries such as 成果物, 多角的, 可視化, 安全性 and 担当者 can distort segmentation and downstream tools such as [noslop](https://github.com/owayo/noslop) when treated as proper nouns. Reclassification requires all three conditions.

1. IPAdic splits the form into known common nouns, verbal nouns or adjectival noun stems followed by a suffix. Only 的 may intervene between nouns, as in 心理 / 的 / 安全 / 性.
2. The final suffix is one of 的, 化, 性, 者, 物, 学, 力, 率, 感, 度, 費, 料, 権, 症, 制, 体, 器, 業, 剤, 員, 官, 数, 罪, 病 or 術.
3. The reading ends with a matching non-proper reading of that suffix in IPAdic.

The result is `名詞,一般`, `名詞,サ変接続` for 化, or `名詞,形容動詞語幹` for 的. The common context IDs are 1285, 1283 and 1287 respectively. Cost, lemma, reading and pronunciation stay unchanged. The builds reclassified 5,830 entries out of about 1,459,000 and 5,842 out of 1,474,000. A separate removal list handles 21 confirmed misreadings. Restricting suffixes protects route names and organizations. Checking readings protects titles such as 鉄道員 (ポッポヤ) but can miss voiced compounds such as 目力. Individual exceptions use `common-words-as-proper-nouns.csv` and `common-word-fixes.csv`.

## Foreign name entries

Single-character family names can change 金がない to キムガナイ or 何なのか to ガナノカ. `dict/user-remove/foreign-names.csv` removes conflicting name parts during `make dict-repair`. The optional `dict/foreign-names/full-names.csv` can be passed to `--remove`. Retaining full names by default preserves readings such as 李白 and 諸葛亮.

`scripts/find_foreign_names.py` checks readings against Unihan. It looks for Korean or Mandarin readings unexplained by Japanese readings, single-character surnames with on-readings, compound surnames such as 司馬, and katakana names outside the Japanese name readings. Adjust `dict/foreign-names/allow.csv` or `deny.csv` and regenerate to correct classifications.

```bash
hasami export --dict dict/ipadic-neologd-sudachi.hsd --output /tmp/lex.csv
python3 scripts/find_foreign_names.py /tmp/lex.csv \
    --parts dict/user-remove/foreign-names.csv \
    --full dict/foreign-names/full-names.csv \
    --audit /tmp/foreign-names-audit.tsv   # List candidates and reasons for review
```

The third column restricts removals to personal names. Without the restriction, 978 unrelated entries in the recommended dictionary would also disappear. Unihan downloads on first use to `.dict-src/unihan/` with a SHA-256 check (Unicode 18.0.0, [Unicode License v3](https://www.unicode.org/license.txt)). The repository does not include that data.
