# C から使う

共有ライブラリを作るには、リポジトリのルートで次を実行する。

```bash
mise exec -- cargo rustc --locked --release --lib --no-default-features --features c-api --crate-type cdylib
```

生成先は Linux では `target/release/libhasami.so`、macOS では `target/release/libhasami.dylib`、
Windows では `target/release/hasami.dll`。`c-api` は `analyzer` を含み、次の例で使う5つの関数を固定名で公開する。
同じバイナリに固定名を公開できるのは1つの版だけ。v26.12.100 以前は `analyzer` だけで固定名を公開していた。

[公開ヘッダ](../include/hasami.h)をインクルードする。次を `sample.c` に保存し、辞書のパスを引数で渡す。

```c
#include <stdio.h>
#include "hasami.h"

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    HasamiAnalyzer* analyzer = hasami_new(argv[1]);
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
    return 0;
}
```

macOS・Linux ではリポジトリのルートでビルドして実行できる。

```shell
cc -std=c11 -Iinclude sample.c -Ltarget/release -lhasami -Wl,-rpath,"$PWD/target/release" -o sample
./sample dict/ipadic-neologd.hsd
```

`HasamiToken` のフィールドは `surface`・`start`・`end`・`pos`・`conj_type`・`conj_form`・`base_form`・`reading`・
`pronunciation`・`is_known`。文字列はすべて UTF-8 のヌル終端。`start` と `end` はバイト位置で、
入力は終端の NUL を除いて最大 `UINT32_MAX` バイトまで扱える。

入力がこの上限を超えた場合や、辞書の参照が不正な場合、読みなどの値の途中に NUL が含まれる場合は、
結果全体を破棄して空のリストを返す。空入力の正常終了とは `hasami_last_error(handle)` で区別できる。
エラーがあればメッセージを返し、次の解析に成功すると `NULL` に戻る。
