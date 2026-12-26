#!/usr/bin/env python3
"""UniDic の CSV を IPAdic 互換の13列に並べ替える。

先頭10列（表層形・左右文脈ID・コスト・品詞4列・活用型・活用形）は共通。
原形・読み・発音には、それぞれ UniDic の語彙素・語彙素読み・発音形出現形を使う。
"""

import csv
import glob
import os
import sys


def convert_file(
    input_path: str, output_path: str, inputs: set[tuple[int, int]]
) -> int:
    """CSV を1ファイル変換する。

    Returns:
        出力したレコードの件数。

    """
    count = 0
    with (
        open(input_path, encoding="utf-8") as inf,
        open(output_path, "a", encoding="utf-8", newline="") as outf,
    ):
        # 別の入力 CSV へのリンクもあるため、全入力と照合してから切り詰める。
        dest = os.fstat(outf.fileno())
        # 一覧を作った後に入力が差し替わっても、今開いているファイルを保護する。
        if (dest.st_dev, dest.st_ino) in inputs or os.path.samestat(
            os.fstat(inf.fileno()), dest
        ):
            sys.exit(f"出力先が入力 CSV と同じファイルです: {output_path}")
        outf.truncate(0)
        reader = csv.reader(inf)
        writer = csv.writer(outf)
        for row in reader:
            if len(row) < 14:
                writer.writerow(row)
                count += 1
                continue
            writer.writerow([*row[:10], row[11], row[10], row[13]])
            count += 1
    return count


def main() -> None:
    """指定ディレクトリ直下の CSV を順に変換する。"""
    if len(sys.argv) != 3:
        print(f"Usage: {sys.argv[0]} <input-dir> <output-dir>", file=sys.stderr)
        sys.exit(1)

    input_dir = sys.argv[1]
    output_dir = sys.argv[2]
    os.makedirs(output_dir, exist_ok=True)

    csv_files = sorted(glob.glob("*.csv", root_dir=input_dir))
    if not csv_files:
        print(f"Error: No CSV files found in {input_dir}", file=sys.stderr)
        sys.exit(1)

    inputs = set()
    for name in csv_files:
        source = os.stat(os.path.join(input_dir, name))
        inputs.add((source.st_dev, source.st_ino))

    total = 0
    for csv_file in csv_files:
        basename = os.path.basename(csv_file)
        output_path = os.path.join(output_dir, basename)
        count = convert_file(os.path.join(input_dir, csv_file), output_path, inputs)
        total += count
        print(f"  {basename}: {count} entries")

    print(f"Converted {len(csv_files)} files ({total} entries) -> {output_dir}")


if __name__ == "__main__":
    main()
