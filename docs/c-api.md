# C から使う

共有ライブラリを作るには、リポジトリのルートで次を実行する。

```shell
mise exec -- cargo rustc --locked --release --lib --no-default-features --features c-api --crate-type cdylib
```

生成先は Linux では `target/release/libhasami.so`、macOS では `target/release/libhasami.dylib`、
Windows では `target/release/hasami.dll`。`c-api` は `analyzer` を含み、次の例で使う5つの関数を固定名で公開する。
同じバイナリに固定名を公開できるのは1つの版だけ。v26.12.100 以前は `analyzer` だけで固定名を公開していた。

```c
#include "hasami.h"

HasamiAnalyzer* analyzer = hasami_new("dict/ipadic-neologd.hsd");
if (!analyzer) {
    fprintf(stderr, "load error: %s\n", hasami_last_error(NULL));
    return 1;
}

HasamiTokenList tokens = hasami_tokenize(analyzer, "東京都に住んでいる");
const char* error = hasami_last_error(analyzer);
if (error) {
    fprintf(stderr, "tokenize error: %s\n", error);
    hasami_free(analyzer);
    return 1;
}

for (uint32_t i = 0; i < tokens.len; i++) {
    printf("%s\t%s\n", tokens.tokens[i].surface, tokens.tokens[i].pos);
}

hasami_free_tokens(tokens);
hasami_free(analyzer);
```

`HasamiToken` のフィールドは `surface`・`start`・`end`・`pos`・`conj_type`・`conj_form`・`base_form`・`reading`・
`pronunciation`・`is_known`（文字列はすべて UTF-8 のヌル終端）。解析中に辞書の不正な参照を見つけたときは、
空のリストを返して `hasami_last_error` にエラーを入れる。
