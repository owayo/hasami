# Using hasami from Rust

[日本語](rust-api.ja.md) | English

The library exposes dictionary-free sentence splitting and optional analysis, dictionary management and C interfaces. [The CLI quickstart](../README.en.md#quickstart) covers the first dictionary download.

## Select the library features

The crate on crates.io is `hasami-nlp`. Alias it to `hasami` in the dependency table. Choose one of these declarations.

```toml
[dependencies]
# Tokenization
hasami = { package = "hasami-nlp", version = "26", default-features = false, features = ["analyzer"] }
# Sentence splitting only
# hasami = { package = "hasami-nlp", version = "26", default-features = false }
# Also download release dictionaries
# hasami = { package = "hasami-nlp", version = "26", default-features = false, features = ["download"] }
# Also build, repair and export dictionaries
# hasami = { package = "hasami-nlp", version = "26", default-features = false, features = ["build"] }
```

| Feature | API | Additional dependencies |
| --- | --- | --- |
| None | `sentence` only | None |
| `analyzer` | `Analyzer`, `Dictionary`, `Token`, part-of-speech helpers and dictionary embedding | memmap2, bytemuck |
| `c-api` | Analyzer plus five fixed C symbols | None |
| `download` | Analyzer plus release downloads | ureq with rustls, sha2, tempfile, serde, serde_json, ruzstd |
| `build` | Analyzer plus `DictBuilder` and `write_lexicon_csv` | csv, encoding_rs |
| `cli` (default) | Command line, build and download | clap, indicatif, serde_json, same-file, winapi-util on Windows |

The calendar version is not a semantic compatibility guarantee. For fixed APIs and dictionary formats use `version = "=<version>"` on crates.io. Git dependencies use the package name `hasami` and can pin a tag or revision.

## First analysis

The library dependency installs neither a CLI nor a dictionary. For morphological analysis, install a matching CLI and obtain the dictionary before calling `Analyzer::load_default()`. Skip this step for sentence splitting.

```bash
cargo install hasami-nlp --locked
hasami dict download
hasami dict path
```

Use `hasami dict download --tag v<version>` for a specific release. To open a local dictionary explicitly, call `Analyzer::load("path/to/dictionary.hsd")`.

```rust
use hasami::Analyzer;

let mut analyzer = Analyzer::load_default()?;
let tokens = analyzer.tokenize("東京都に住んでいる");

for token in &tokens {
    println!("{}\t{}\t{}", token.surface, token.pos, token.reading);
}

// Inflection type and form are empty strings for uninflected and unknown words.
let tokens = analyzer.tokenize("読み込み、");
println!("{} {}", tokens[0].conj_type, tokens[0].conj_form); // 五段・マ行 連用形

// Batch analysis
let results = analyzer.tokenize_batch(&["文1", "文2", "文3"]);
```

`tokenize` panics on invalid dictionary references. Verify the file with `hasami info --verify` or use the fallible API for unverified dictionaries.

```rust
match analyzer.try_tokenize("東京都に住んでいる") {
    Ok(tokens) => { /* ... */ }
    Err(e) => eprintln!("Corrupt dictionary: {e}"),
}
```

A `Token` exposes `surface`, `start`, `end`, `pos`, `conj_type`, `conj_form`, `base_form`, `reading`, `pronunciation`, `word_cost` and `is_known`. Offsets count UTF-8 bytes in the original input and exclude the end. The tag has four levels. Unknown and uninflected words have empty inflection fields.

`is_known=false` can also identify a quantity or unit synthesized by a rule. For some katakana area expressions, the numeric lemma is a validated ASCII integer and the unit lemma is 平方メートル. The surface and offsets still describe the original input. See [reading corrections](architecture.md#readings-and-character-width).

Use `Dictionary::from_file(&file)` to map an open file. Never truncate or modify a mapped file. Write a replacement under another name and rename it into place as build, merge and repair do. Existing mappings continue to reference their original data.

`Dictionary::for_each_surface` lends each distinct surface once as a `&str` in unspecified order and returns the count on success. Corruption can produce an error after earlier callbacks have run. For owned strings in byte order use `Dictionary::surfaces()`.

## Normalize one quantity or identifier

After classifying a complete span, call `quantity_pronunciation` for a quantity such as `32bit` or `normalize_identifier` for an ID. Both use dictionary data and rules without loading a model. Both return `Result<Option<String>, DictError>`. A missing result means the calling application should fall back to its own handling.

```rust
fn normalize_scalar(
    analyzer: &mut hasami::Analyzer,
    input: &str,
    is_quantity: bool,
) -> Result<Option<String>, hasami::DictError> {
    if is_quantity {
        return analyzer.quantity_pronunciation(input);
    }
    analyzer.normalize_identifier(input)
}
```

Try quantity handling first. If it declines, keep the quantity classification. A complete known word or unsupported boundaries, units or readings can prevent normalization. Additional ASCII units include `bit`, `mph`, `kcal`, `kcal/h`, `km2`, `km/h` and `m/s`. The complete spelling and boundaries of `mg/dL` are required. This does not introduce a reading for `dL` alone.

For a known ASCII alphanumeric ID, the result preserves the original input before applying length or case restrictions. This preserves a possible custom reading without validating it. Keep returned text or katakana unchanged through subsequent numeric conversion.

Unknown IDs eligible for spelling start with an uppercase ASCII letter, contain a digit, have at least five characters, and otherwise use uppercase letters, digits and isolated internal hyphens or underscores. Each digit is read separately. Separators are silent. Dictionary stems and identifier boundaries can block the rule. For example, known `C3PO` stays intact, an eligible `ZX1B-90Q` is spelled out, and unknown `GPT-5.02` returns `None`.

When explicitly classified as numeric IDs, ASCII postal patterns (three and four digits) and restricted telephone patterns can also use digit readings. The latter begin with 0, total ten or eleven digits, and have groups of two to five, one to four, then four digits. This API does not infer the meaning of a phone number, postal code, date, range or ISBN, or change ordinary tokenization.

### Check quantities in context

`Analyzer::quantity_spans(input)` analyzes the whole input once. Each `QuantitySpan` contains original byte offsets `start` and `end` and the selected `pronunciation`. Known words, spaces between number and unit, leading zeros, negative numbers, protected identifiers and unexpected readings can exclude candidates. Only full numeric expressions qualify. Neither the prefix `2cm` of `2cm³` nor `2kg` in `2kgＸ` qualifies. The 点 in `3点12本` is treated as a decimal point, while `3点 12本` allows two checks.

Use complete spans. `Analyzer::known_word_spans(input)` returns the selected known words as `Vec<Range<usize>>` inside a `Result`. The ranges help prevent edits inside longer words. Dictionary membership alone cannot validate a pronunciation or classify a quantity.

### Retrieve actual pronunciation changes

`Analyzer::contextual_reading_spans(input)` returns `Result<Vec<ContextualReadingSpan>, DictError>`. The original byte range and corrected `pronunciation` describe only changes made by normal analysis.

For example, a known common noun 値 with reading and pronunciation ネ can change to アタイ in confirmed patterns such as 式自体が値を返す or とりうる最大の値. Isolated keywords, quoted fragments, custom readings and protected identifiers do not establish the pattern. Another correction changes シンドセブン to シンドナナ for 震度7 with a confirmed grammatical context such as を観測した or を記録した. An isolated 震度7 or a title need not change.

Apply replacements in the original coordinate system. Reanalyzing the edited text may change neighboring tokens, tags, positions and downstream prosody.

## Default dictionary location

`Analyzer::load_default()` checks `HASAMI_DICT` before the [data directory](dictionaries.md#distributed-dictionaries). Use `hasami::analyzer::data_dir()` and `preferred_dict_in(dir)` to reuse the search rules. A missing dictionary gives `DictError::NotFound` with the attempted location.

```rust
let mut analyzer = match hasami::Analyzer::load_default() {
    Ok(a) => Some(a),
    Err(hasami::DictError::NotFound(_)) => None, // Continue without a dictionary
    Err(e) => return Err(e.into()),
};
```

## Download dictionaries

Enable `download`. The same code backs the CLI. Resolve a matching release catalog, check format compatibility and pick the recommended entry.

```rust
use hasami::download::{self, DownloadOptions};

// Download the recommended dictionary for this version of hasami.
let catalog = download::catalog(download::CURRENT_TAG)?;
catalog.check_format()?; // Check that this library can read the format.
let dict = catalog.find(download::RECOMMENDED).expect("catalog should contain the recommended dictionary");
let dir = hasami::analyzer::data_dir().expect("expected a data directory");
let mut progress = |received: u64, total: u64| eprint!("\r{received} / {total}");
let options = DownloadOptions {
    progress: Some(&mut progress),
    ..DownloadOptions::default()
};
let outcome = download::download(dict, &dir, options)?; // Skip the request if the file is already valid.
let analyzer = hasami::Analyzer::load(outcome.path())?;
```

A matching file avoids a repeat transfer. Size, SHA-256 and dictionary loading are checked before installation. Only a missing compressed asset (HTTP 404) causes a retry with the uncompressed file. Other network, verification or decompression errors preserve the previous file.

Share a `Client` for catalog and dictionary requests. `ProxySetting::Env` uses the environment, `None` disables proxies and `Url` supplies an explicit one. `DownloadEvent::UncompressedFallback` fires before the raw request. Progress restarts at zero with the new total.

```rust
use hasami::download::{Client, HttpOptions, ProxySetting, DownloadEvent};

let client = Client::new(HttpOptions {
    proxy: ProxySetting::None,
    user_agent: Some("my-app/1.0"),
})?;
let base = "https://mirror.example.com/hasami";
let catalog = client.catalog_from(base)?; // Use client.catalog(tag) for a release tag.
catalog.check_format()?;
let dict = catalog.find("ipadic").expect("expected ipadic in the catalog");
let outcome = client.download_with_events(dict, &dir, DownloadOptions {
    base_url: Some(base),
    ..DownloadOptions::default()
}, &mut |event| {
    if let DownloadEvent::UncompressedFallback { uncompressed_url, .. } = event {
        eprintln!("Compressed file unavailable. Fetching {uncompressed_url}");
    }
})?;
```

`DistributedDict.file` names the remote asset, for example `ipadic-<version>.hsd`. `dict.local_file()` gives `ipadic.hsd`. `Outcome::path()` yields the installed path. A caller can pin size and hash with `DistributedDict::new` and optionally supply compressed metadata. The example below uses a legacy release naming scheme. For versioned assets, set `dict.file` to the actual asset name.

```rust
let dict = download::DistributedDict::new(
    "ipadic",
    18_125_804,
    "e917bcdcdb45893fb4dd9b2de88ccb11dba2ecad2471dd0f62bd674a7f89ed73",
);
let base = download::release_url("v26.9.103");
let options = DownloadOptions {
    base_url: Some(&base), // Defaults to the release for this version of hasami.
    ..DownloadOptions::default()
};
download::download(&dict, &dir, options)?;
```

Use `download::verify(path, &dict)` for an offline check, `download::install(file, Some(&dict), &dir, force)` for local files and `download::catalog_from(url)` for a mirror. The HTTP implementation uses rustls with OS certificate verification. Decompression uses ruzstd.

## Embed a dictionary

`hasami::include_hsd!` resolves the path relative to the source file and aligns the data to 64 bytes. `Dictionary::from_static` references the bytes directly.

```rust
use hasami::{Analyzer, Dictionary};

// The path is relative to this file, as with include_bytes!().
static IPADIC: &[u8] = hasami::include_hsd!("../dict/ipadic.hsd");

let dict = Dictionary::from_static(IPADIC)?;
let mut analyzer = Analyzer::from_dict(dict);
```

The minimum alignment is eight bytes. Plain `include_bytes!` cannot guarantee it. Misalignment returns `DictError::Invalid`. Use `Dictionary::from_bytes` for a copy into aligned storage. An explicit aligned wrapper is another option.

```rust
#[repr(C, align(64))]
struct Aligned<T: ?Sized>(T);

static IPADIC: &Aligned<[u8]> = &Aligned(*include_bytes!("../dict/ipadic.hsd"));

let dict = hasami::Dictionary::from_static(&IPADIC.0)?;
```

## Sentence splitting without a dictionary

`hasami::sentence` has no dependencies when all features are disabled. It matches brackets before looking for sentence ends, protects names like `Yahoo!ニュース` and `モーニング娘。`, and handles URL punctuation, `!important` and decimal forms such as `３．１４`. A full-width period between an alphanumeric and a digit can also join sentences in ambiguous text.

Exception matching folds full-width ASCII and rejects accidental suffix matches. Final punctuation in a name is protected only before a continuation. A likely sentence opener such as もう can restore the break. The index for roughly 19,000 exceptions is built at compile time. See `BUILTIN_EXCEPTIONS_VERSION`, `is_sentence_ender`, `ascii_run_is_ender`, `closing_bracket` and `is_closing_bracket`.

```rust
use hasami::sentence::{self, LineBreaks, SplitOptions};

let text = "「うまく行くかな？」と思った。Yahoo!ニュースを見た。";
let sentences: Vec<&str> = sentence::split(text, &SplitOptions::default())
    .into_iter()
    .map(|s| &text[s.range])
    .collect();
assert_eq!(sentences, ["「うまく行くかな？」と思った。", "Yahoo!ニュースを見た。"]);

// Split on line breaks and add exceptions. Reuse the Splitter across inputs.
let options = SplitOptions {
    line_breaks: LineBreaks::Split,
    extra_exceptions: &["ヤッター!マン"],
    ..SplitOptions::default()
};
let splitter = sentence::Splitter::new(&options);

// Supply byte offsets for line breaks removed from the input.
let text = "一行目の途中で折り返して続く文。二文目";
let breaks = ["一行目の途中で折り返して".len()];
let sentences = sentence::Splitter::default().split_with_breaks(text, &breaks);
```

Reuse a `Splitter` for repeated input. `split_with_breaks` accepts byte positions of removed line breaks. For length checks inside brackets, use `split_fragments` or `split_fragments_with_breaks`. A fragment never crosses a sentence boundary. Closing brackets stay with preceding punctuation and line breaks inside brackets do not force a split.

```rust
let text = "彼は「今日は休む。明日は行く。」と言った。";
let fragments: Vec<&str> = sentence::Splitter::default()
    .split_fragments(text)
    .into_iter()
    .map(|s| &text[s.range])
    .collect();
assert_eq!(fragments, ["彼は「今日は休む。", "明日は行く。」", "と言った。"]);
```

`chunk_ends` supplies candidate boundaries to limit lattice size. Ordinary analysis also avoids cutting through dictionary entries on one line. `tokenize_sentences` splits without consulting the dictionary first. Protect custom forms such as 甲!乙 with `SplitOptions::extra_exceptions` when you need both stages to keep them intact. Token offsets still refer to the entire input.

```rust
for (sentence, tokens) in analyzer.tokenize_sentences(text, &SplitOptions::default()) {
    println!("{}: {} tokens", &text[sentence.range.clone()], tokens.len());
}
```

## IME term shapes and reading comparison

With `analyzer`, `Analyzer::try_classify_term` returns a `TermReport` with the selected tokens, coverage and a `TermShape` for a known word, compound noun, quantity, phrase or term with unknown words. Tag checks assume IPAdic. Empty or incompletely covered input yields `Other`. Quantity and dependent-word checks precede the unknown-word check.

```rust
use hasami::{Analyzer, ime::TermShape};

let mut analyzer = Analyzer::load("dict/ipadic.hsd")?;
let report = analyzer.try_classify_term("猫")?;
assert!(report.covers_input);
assert_eq!(report.shape, TermShape::KnownWord);
```

`Token::is_dependent` recognizes particles, auxiliaries, dependent words and inflectional suffixes. `Token::is_content_word` selects independent nouns, verbs, adjectives and adverbs. Check `is_known` separately when needed. Callers decide which terms to register.

`kana::reading_key` normalizes hiragana and half-width kana to full-width katakana, composes voicing marks and folds full-width ASCII and spaces. Long vowels, small kana, letter case and digit readings remain distinct. `to_katakana` and `to_hiragana` convert single characters.

```rust
use hasami::kana::reading_key;
assert_eq!(reading_key("がっこう"), reading_key("ｶﾞｯｺｳ"));
assert_ne!(reading_key("コー"), reading_key("コウ"));
```

## Coarse tags, negation and mora counts

`Token::coarse_pos` maps IPAdic and UniDic tags to `CoarsePos`. Possessive の maps to `CaseParticle`, while の in 行くのが is a `FormalNoun`. Kana spellings of こと, もの and わけ can identify formal nouns. Passive and causative れる and せる and auxiliary stems such as そう map to `AuxVerb`. Some distinctions such as しか still depend on the dictionary.

Punctuation categories distinguish sentence ends, commas and opening and closing brackets by surface. Unit symbols such as %, ℃, ㎏ and ㍍ map to `NounSuffix` even when tagged as symbols or unknown words.

`Token::is_negation` uses the lemma for ない, ぬ, ん and ず. `Token::mora_count` prefers pronunciation, falling back to the reading. Small glides combine with the previous kana. A geminate, nasal or long vowel counts as one mora. Combining voicing marks add none. For example, ｳﾞｨｰﾅｽ has four morae.

`analyzer::format_mecab` and `push_mecab` always emit four tag fields, conjugation type and form, lemma, reading and pronunciation. Missing values become `*`.

```rust
use hasami::CoarsePos;

let tokens = analyzer.tokenize("運用コストの削減の実現");
let chained = tokens
    .iter()
    .filter(|t| &*t.surface == "の" && t.coarse_pos() == CoarsePos::CaseParticle)
    .count();
assert_eq!(chained, 2);

let tokens = analyzer.tokenize("行かないわけではない");
assert_eq!(tokens.iter().filter(|t| t.is_negation()).count(), 2);

let morae: usize = analyzer.tokenize("東京に行った").iter().map(|t| t.mora_count()).sum();
assert_eq!(morae, 8); // トーキョー ニ イッ タ
```

## Concurrent analysis

Cloning an `Analyzer` shares the mapped dictionary through `Arc`. Each worker gets its own lattice workspace. `prewarm` reads the relevant pages before the first request.

```rust
use hasami::Analyzer;

let analyzer = Analyzer::load("dict/ipadic-neologd.hsd")?;
analyzer.prewarm(); // Read dictionary pages ahead of the first call.

let inputs: Vec<&str> = vec!["文1", "文2", "文3", "文4"];
let results: Vec<Vec<_>> = std::thread::scope(|s| {
    inputs
        .iter()
        .map(|input| {
            let mut worker = analyzer.clone(); // Share the dictionary, allocate a fresh workspace.
            s.spawn(move || worker.tokenize(input))
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect()
});
```
