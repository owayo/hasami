//! .hsd の LEB128 varint（u32、最大 5 バイト）
//!
//! 素性レコードの文法番号・文字列の長さと、trie の末尾レコードの長さに使う。
//! 下位 7 ビットから順に 1 バイトずつ置き、後ろに続くバイトがあるときは最上位ビットを立てる。

/// varint の最大バイト数（u32 は 7 ビット × 5 に収まる）
const MAX_LEN: usize = 5;

/// `value` を最短の varint で `buf` の末尾に書く
pub(super) fn push(buf: &mut Vec<u8>, mut value: u32) {
    while value >= 0x80 {
        buf.push((value as u8) | 0x80);
        value >>= 7;
    }
    buf.push(value as u8);
}

/// `buf[pos..]` の varint を読み、(値, 読んだ後の位置) を返す
///
/// 途中で切れる・5 バイトを超える・u32 に収まらない場合は None。
/// 5 バイト以内で終わる冗長な表現（`80 00` など）は受け入れる。
pub(super) fn read(buf: &[u8], mut pos: usize) -> Option<(u32, usize)> {
    let mut value = 0u32;
    for i in 0..MAX_LEN {
        let b = *buf.get(pos)?;
        pos += 1;
        let payload = u32::from(b & 0x7F);
        // 5 バイト目は下位 4 ビットしか使えない（32 ビットを超える）
        if i == MAX_LEN - 1 && payload > 0x0F {
            return None;
        }
        value |= payload << (7 * i);
        if b & 0x80 == 0 {
            return Some((value, pos));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_uses_the_shortest_encoding() {
        for (v, len) in [
            (0u32, 1),
            (1, 1),
            (127, 1),
            (128, 2),
            (300, 2),
            (16_383, 2),
            (16_384, 3),
            (u32::MAX, 5),
        ] {
            let mut buf = Vec::new();
            push(&mut buf, v);
            assert_eq!(buf.len(), len, "{v}");
            assert_eq!(read(&buf, 0), Some((v, len)), "{v}");
        }
        assert_eq!(
            read(&[0xFF, 0xFF, 0xFF, 0xFF, 0x0F], 0),
            Some((u32::MAX, 5))
        );
    }

    #[test]
    fn read_starts_at_the_given_position() {
        let mut buf = vec![0xAA, 0xBB];
        push(&mut buf, 300);
        buf.push(0xCC);
        assert_eq!(read(&buf, 2), Some((300, 4)));
        assert_eq!(read(&buf, buf.len()), None);
    }

    #[test]
    fn read_rejects_broken_encodings() {
        // 途中で切れる
        assert_eq!(read(&[], 0), None);
        assert_eq!(read(&[0x80], 0), None);
        assert_eq!(read(&[0xFF, 0xFF, 0xFF, 0xFF], 0), None);
        // 6 バイト以上
        assert_eq!(read(&[0x80, 0x80, 0x80, 0x80, 0x80, 0x00], 0), None);
        // 5 バイト目が u32 を超える
        assert_eq!(read(&[0xFF, 0xFF, 0xFF, 0xFF, 0x1F], 0), None);
        assert_eq!(read(&[0x80, 0x80, 0x80, 0x80, 0x10], 0), None);
    }

    #[test]
    fn read_accepts_redundant_encodings_within_five_bytes() {
        assert_eq!(read(&[0x80, 0x00], 0), Some((0, 2)));
        assert_eq!(read(&[0x81, 0x80, 0x80, 0x80, 0x00], 0), Some((1, 5)));
    }
}
