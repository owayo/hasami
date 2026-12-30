# Using hasami from C

[日本語](c-api.ja.md) | English

Build the shared library from the repository root.

```bash
mise exec -- cargo rustc --locked --release --lib --no-default-features --features c-api --crate-type cdylib
```

The output is `target/release/libhasami.so` on Linux, `target/release/libhasami.dylib` on macOS, or `target/release/hasami.dll` on Windows. The `c-api` feature enables `analyzer` and exports the five functions in the example under fixed symbol names. Only one version can export them in a binary. Through v26.12.100, `analyzer` alone exported those names.

Include the [public header](../include/hasami.h). Save the example as `sample.c` and pass a dictionary path as the first argument.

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

On macOS and Linux, compile and run it from the repository root.

```bash
cc -std=c11 -Iinclude sample.c -Ltarget/release -lhasami -Wl,-rpath,"$PWD/target/release" -o sample
./sample dict/ipadic-neologd.hsd
```

`HasamiToken` exposes `surface`, `start`, `end`, `pos`, `conj_type`, `conj_form`, `base_form`, `reading`, `pronunciation`, and `is_known`. Strings use NUL-terminated UTF-8. Offsets count bytes. The maximum input length is `UINT32_MAX` bytes excluding the terminating NUL.

An oversized input, invalid dictionary reference, or embedded NUL in a field such as a reading discards the entire result and returns an empty list. Check `hasami_last_error(handle)` to distinguish a failure from a successful empty input. The result is specific to that handle and is `NULL` before the first analysis and after a successful analysis.

If `hasami_new` fails, call `hasami_last_error(NULL)`. It reports the most recent call to `hasami_new` or `hasami_tokenize` on the current thread, returning `NULL` if that call succeeded.

The library owns the message. It remains valid until the next analysis on the same handle or until that handle is freed. For a `NULL` handle, the message lasts until the next creation or analysis on that thread or until the thread exits.
