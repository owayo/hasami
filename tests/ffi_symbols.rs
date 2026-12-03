//! C の固定名と Rust の関数を同じ実行ファイルから参照し、重複定義・未定義をリンク時に検出する。
#![cfg(feature = "analyzer")]

macro_rules! check_ffi_symbols {
    ($($name:ident),+ $(,)?) => {
        mod c {
            #[cfg(feature = "c-api")]
            unsafe extern "C" {
                $(pub fn $name();)+
            }

            // C API を提供する旧版の代わりに、同じ5つの固定名を定義する。
            $(
                #[cfg(not(feature = "c-api"))]
                #[unsafe(no_mangle)]
                pub extern "C" fn $name() {}
            )+
        }

        #[test]
        fn rust_functions_link_alongside_all_five_c_symbols() {
            $(
                std::hint::black_box(c::$name as *const ());
                std::hint::black_box(hasami::ffi::$name as *const ());
            )+
        }
    };
}

check_ffi_symbols!(
    hasami_new,
    hasami_free,
    hasami_tokenize,
    hasami_free_tokens,
    hasami_last_error
);
