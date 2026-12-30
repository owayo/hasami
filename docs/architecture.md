# How hasami analyzes text

[日本語](architecture.ja.md) | English

hasami looks up prefixes in a character-based double-array trie. It adds these matches and unknown-word candidates to a lattice. Viterbi selects the path with the lowest total word and connection cost.

The [HSD v6 format](hsd-v6.md) stores a regular entry in four bytes if the left and right context IDs match for every regular entry. When opening a memory-mapped dictionary, hasami checks the header and small tables. It reads the pages it needs during analysis. See the [dictionary guide](dictionaries.md#hsd-format) for the file layout and the [performance notes in Japanese](performance.md) for measurements.

```mermaid
flowchart TD
    IN[Input text] --> TRIE["Double-array trie<br/>Find dictionary prefixes"]
    TRIE --> UNK["Character classes<br/>Generate unknown-word candidates"]
    UNK --> LAT["Lattice<br/>Add candidates at each position"]
    LAT --> VIT["Viterbi<br/>Minimize word and connection costs"]
    VIT --> OUT["Tokens<br/>Decode tags, inflections and readings on the best path"]
```

## Whitespace

Like MeCab, hasami skips characters in the `SPACE` class of `char.def`, including ASCII spaces, tabs and newlines. The words on either side connect directly. In データを CSV で出力する, the particle で connects to CSV. When a space had its own node, the connection cost favored the conjunction で instead.

`start` and `end` are UTF-8 byte offsets in the original input. Skipped spaces leave gaps between tokens. Concatenating token surfaces therefore loses those spaces. IPAdic includes the full-width space as a dictionary entry (記号,空白), so it produces a token.

## Unknown words

The `group` and `length` fields of `char.def` determine whether to try the entire run of one character class and how many prefixes to try. For each candidate, hasami adds one node per matching `unk.def` template. IPAdic has six or seven templates for Latin letters, katakana, kanji and hiragana. Neighboring words help determine the winning part of speech. For example, Zoom in Zoomの会議 is an organization name. Trying every template increases analysis time by about 15%.

Three rules account for differences from MeCab.

- A whole run of katakana has a fixed unknown-word cost (9,461 in IPAdic). It can beat a sequence of known words. For runs of at least three characters, hasami omits that candidate if known words of at least three characters each cover the run without gaps. The first word may start before the run and the last may end after it. This lets オススメ / アプリ stay separate while keeping ドミニク together even if ドミ and ニク are both known.
- If an unknown katakana token of at least three characters wins and has a dictionary entry with the same surface, hasami keeps the segmentation and uses that entry's features. For multiple matches it minimizes word and neighboring connection costs. The token has `is_known = true` and retains the unknown node's `word_cost`.
- Grouping has no 25-character limit. A 32-character ID can remain a single candidate.

The table counts boundary changes on 130,000 lines of news with the recommended dictionary. Both columns use the same baseline, an earlier implementation that stopped grouping after two characters.

| Change from the baseline | MeCab-style candidates | With the three rules |
| --- | ---: | ---: |
| Known sequence to one token (オススメ / アプリ to オススメアプリ) | 9,787 | 5,528 |
| Fragments to one token (ク / オリ / ティ to クオリティ) | 2,075 | 2,056 |
| Known sequence to a sequence with an unknown word, or a split known word | 45 | 13 |

Remaining merges include compounds with short components (ポータブルナビ) and names missing from the dictionary (レナード).

## Skipping inactive correction passes

A correction that needs a particular input character can skip a chunk that lacks it. For example, the year rule needs 年. [The character checks](../src/anchors.rs) collect the relevant characters during `ChunkChars::fill` for each chunk and `AsciiPlan::new` for the entire input. Each rule defines its own necessary condition in `may_apply` or `may_find`. The same approach avoids unnecessary checks for dictionary entries crossing number or unit boundaries.

These conditions depend on the original input and stay valid after earlier passes merge or replace tokens. [Tests](../src/analyzer/gating_tests.rs) compare every field and query result with a reference run that always invokes the passes (`anchors::ungated`).

## Readings and character width

The analyzer can fill missing kana readings from the surface, including half-width kana and combining marks within a token (ｶﾞｯｺｳ → ガッコウ). It preserves input bytes, dictionary keys and offsets. Full-width Latin letters follow the same spelling and unit rules as ASCII.

| Input | What determines the reading |
| --- | --- |
| `3F`, `3 F` | Adjacent F is a unit (ファラド). A space, tab or newline makes it a letter (エフ). A known three-letter word such as NASA can retain its dictionary reading ナサ. |
| `170cm`, `6kg` | After verifying the number and unit in context, the analyzer can treat an unknown unit as a counter. Pronunciations include ヒャクナナジュッセンチメートル and ロッキログラム. |
| 三本, 一回, 三百本 | Standard adjacent numerals and counters follow sound changes such as サン / ボン, イッ / カイ and サン / ビャッ / ポン. A nonstandard dictionary reading can prevent the change. |
| 一人, 二人, 八日 | The full number determines the native reading. 八日 has reading ヨウ / カ and pronunciation ヨー / カ. 十二人 keeps its regular reading. |
| `２０１６年１１月１日`, 二〇四二年 | Full-width integers and kanji digits without place markers can become a single numeral in recognized dates and quantities. The original surface and byte range remain available. |
| `長さ720m3分26秒` | If the distance and time satisfy the boundary and range checks, the analyzer reads m as meters and 3 as minutes. This prevents `m3` from consuming the minute digit. |
| 震度7を観測した | A measurement context selects シンドナナ. A title, quotation or bare name can keep its dictionary reading. |
| 佐藤さん外二名 | In a verified list of people, 外 reads ホカ. The same rule leaves 敷地外二名 unchanged. |

Rules for decimals, identifiers, calendar months, homographs and idioms each check their own context. For instance, a digit sequence inside an identifier is protected even when a substring looks like a valid quantity. The [Rust API](rust-api.md#check-quantities-in-context) exposes queries using the original text. The [detailed rules in Japanese](architecture.ja.md#読みと字幅) list the accepted patterns, exceptions and counterexamples.
