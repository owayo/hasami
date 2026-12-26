"""検証済みの HSD v6 で、素性位置を 24 ビットに収められるか調べる。"""

import hashlib
import json
import struct
import sys
from pathlib import Path


def measure(path):
    data = path.read_bytes()
    magic, version, flags, count = struct.unpack_from("<8sIII", data)
    if magic != b"HSMDICT\0" or version != 6:
        raise ValueError("HSD v6 の辞書を指定してください")
    sections = {}
    for i in range(count):
        key, start, length = struct.unpack_from("<I4xQQ", data, 64 + 24 * i)
        if start + length > len(data):
            raise ValueError("セクションがファイルの範囲外です")
        sections[key] = memoryview(data)[start : start + length]

    offsets = sections[7]
    entries = len(sections[6]) // (4 if flags & 2 else 6)
    if not entries or len(offsets) != 4 * entries:
        raise ValueError("エントリ数と素性位置の個数が一致しません")
    maximum = 0
    overflow = 0
    for (offset,) in struct.iter_unpack("<I", offsets):
        maximum = max(maximum, offset)
        overflow += offset >= 1 << 24
    if maximum >= len(sections[8]):
        raise ValueError("素性位置が範囲外です")
    return {
        "name": path.name,
        "sha256": hashlib.sha256(data).hexdigest(),
        "bytes": len(data),
        "sections": {key: len(value) for key, value in sorted(sections.items())},
        "entries": entries,
        "max_offset": maximum,
        "required_bits": maximum.bit_length(),
        "overflow": overflow,
    }


if __name__ == "__main__":
    print(json.dumps([measure(Path(arg)) for arg in sys.argv[1:]], indent=2))
