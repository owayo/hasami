#ifndef HASAMI_H
#define HASAMI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct HasamiAnalyzer HasamiAnalyzer;

/* 文字列はすべて UTF-8。トークンと文字列はリストを解放するまで参照できる。 */
typedef struct {
    const char *surface;
    uint32_t start;
    uint32_t end;
    const char *pos;
    const char *conj_type;
    const char *conj_form;
    const char *base_form;
    const char *reading;
    const char *pronunciation;
    uint8_t is_known;
} HasamiToken;

typedef struct {
    const HasamiToken *tokens;
    uint32_t len;
    uint32_t capacity;
} HasamiTokenList;

HasamiAnalyzer *hasami_new(const char *dict_path);
void hasami_free(HasamiAnalyzer *handle);
HasamiTokenList hasami_tokenize(HasamiAnalyzer *handle, const char *text);
/* 返されたリストを変更せず、一度だけ解放する。 */
void hasami_free_tokens(HasamiTokenList list);
/* 指定したハンドルの解析エラーを返す。エラーがなければ NULL。
   handle が NULL の場合は同じスレッドの直前の生成・解析の結果を参照する。
   戻り値の文字列は解放しないこと。 */
const char *hasami_last_error(const HasamiAnalyzer *handle);

#ifdef __cplusplus
}
#endif
#endif
