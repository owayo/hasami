"""保存した測定値を検査し、設定ごとの中央値と四分位範囲を再集計する。"""

import json
import statistics
from pathlib import Path

ROOT = Path(__file__).parent


def main():
    """API とプロセス全体の測定を分け、Markdown の表を出力する。"""
    manifest = json.loads((ROOT / "manifest.json").read_text(encoding="utf-8"))
    samples = [
        json.loads(line)
        for line in (ROOT / "api.jsonl").read_text(encoding="utf-8").splitlines()
    ]
    cli = json.loads((ROOT / "cli.json").read_text(encoding="utf-8"))
    runs = manifest["rounds"]
    iterations = manifest["iterations"]
    expected = {(r, i) for r in range(runs) for i in range(iterations)}
    names = manifest["analyzers"]
    if set(names) != {row["name"] for row in samples} or set(names) != set(cli):
        raise ValueError("設定が一致しません")
    print(
        "| 設定 | ロード ms | 初回まで ms | 全行 ms | IQR ms | RSS MiB | 起動込み ms | 同 CPU ms | トークン数 |"
    )
    print("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
    for name, config in names.items():
        rows = [row for row in samples if row["name"] == name]
        actual = {(row["round"], row["iteration"]) for row in rows}
        if len(rows) != len(expected) or actual != expected:
            raise ValueError(f"{name} の反復に重複または欠落があります")
        for row in rows:
            if (
                [row["tokens"], row["checksum"]] != config["expected"]
                or row["lines"] != manifest["corpus"]["lines"]
                or row["bytes"] != manifest["corpus"]["size"]
                or row["threads"] != 1
                or row["warmup"] != manifest["warmup"]
            ):
                raise ValueError(f"{name} の入力または結果が一致しません")
        # 1 プロセスで共通の値は各ラウンドで 1 回だけ数える。
        first = [row for row in rows if row["iteration"] == 0]
        load = statistics.median(row["load_ns"] for row in first) / 1e6
        initial = statistics.median(row["load_first_ns"] for row in first) / 1e6
        rss = statistics.median(row["peak_rss_bytes"] for row in first) / 2**20
        times = [row["wall_ns"] / 1e6 for row in rows]
        q1, median, q3 = statistics.quantiles(times, method="inclusive")
        if len(cli[name]) != manifest["cli_runs"] or any(
            r["exit_code"] != 0
            or r["time_wall_clock"]["unit"] != "second"
            or r["time_cpu"]["unit"] != "second"
            for r in cli[name]
        ):
            raise ValueError(f"{name} のプロセス測定が不正です")
        elapsed = statistics.median(r["time_wall_clock"]["value"] for r in cli[name])
        cpu = statistics.median(r["time_cpu"]["value"] for r in cli[name])
        tokens = config["expected"][0]
        print(
            f"| {name} | {load:.3f} | {initial:.3f} | {median:.3f} | "
            f"{q3 - q1:.3f} | {rss:.1f} | {elapsed * 1000:.3f} | "
            f"{cpu * 1000:.3f} | {tokens:,} |"
        )


if __name__ == "__main__":
    main()
