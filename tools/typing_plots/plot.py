#!/usr/bin/env python3
"""Real vs generated inter-keystroke intervals (#76).

Reads target/typing-plots/intervals.csv written by the ignored test
`export_typing_intervals` and draws, for transitions within a word and
between words:
  * IKI distributions (log scale), real against generated;
  * lag plots ln IKI(n) against ln IKI(n-1), the autoregressive part.
"""

import argparse
import csv
import json
import math
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402

TRANSITIONS = [("within", "Within a word"), ("between", "Between words")]
SOURCES = [("real", "Real", "#1f6feb"), ("generated", "Generated", "#e8590c")]


def load(path):
    rows = {}
    with open(path, newline="") as f:
        for row in csv.DictReader(f):
            prev = float(row["prev_ms"]) if row["prev_ms"] else None
            key = (row["source"], row["transition"])
            rows.setdefault(key, []).append((float(row["iki_ms"]), prev))
    return rows


def log_bins(values, count=40):
    lo, hi = max(min(values), 5.0), max(values)
    if hi <= lo:
        hi = lo * 2
    step = (math.log(hi) - math.log(lo)) / count
    return [math.exp(math.log(lo) + i * step) for i in range(count + 1)]


def describe(values):
    values = sorted(values)
    n = len(values)
    median = values[n // 2]
    mean = sum(values) / n
    return f"n={n}, median {median:.0f} ms, mean {mean:.0f} ms"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--dir", default="target/typing-plots")
    parser.add_argument("--out", default="docs/typing-plots")
    args = parser.parse_args()

    data_dir, out = Path(args.dir), Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    rows = load(data_dir / "intervals.csv")
    profile_path = data_dir / "profile.json"
    profile = json.loads(profile_path.read_text()) if profile_path.exists() else None

    fig, axes = plt.subplots(2, 2, figsize=(13, 9))
    for col, (transition, title) in enumerate(TRANSITIONS):
        every = [iki for (src, tr), r in rows.items() if tr == transition for iki, _ in r]
        if not every:
            continue
        bins = log_bins(every)

        hist = axes[0][col]
        for source, label, color in SOURCES:
            values = [iki for iki, _ in rows.get((source, transition), [])]
            if values:
                hist.hist(values, bins=bins, density=True, alpha=0.45, color=color,
                          label=f"{label}: {describe(values)}")
        hist.set_xscale("log")
        hist.set_xlabel("IKI, ms (log scale)")
        hist.set_ylabel("density")
        title_text = title
        if profile:
            m = profile[transition]
            title_text += (f"\nfitted: φ={m['phi']:.2f}, θ={m['theta']:.2f}, "
                           f"δ={m['delta']:.2f}, σ={m['sigma']:.2f}, σ'={m['sigma_dis']:.2f}")
        hist.set_title(title_text)
        hist.legend(fontsize=8)

        lag = axes[1][col]
        for source, label, color in SOURCES:
            pairs = [(p, iki) for iki, p in rows.get((source, transition), []) if p]
            if pairs:
                lag.scatter([p for p, _ in pairs], [i for _, i in pairs], s=8, alpha=0.4,
                            color=color, label=label)
        lag.set_xscale("log")
        lag.set_yscale("log")
        lag.set_xlabel("previous IKI, ms")
        lag.set_ylabel("IKI, ms")
        lag.set_title(f"{title}: dependence on the previous interval")
        lag.legend(fontsize=8)

    fig.suptitle("Keystroke intervals: real typing vs TypeText")
    fig.tight_layout()
    target = out / "intervals.png"
    fig.savefig(target, dpi=130)
    print(f"written {target}")


if __name__ == "__main__":
    main()
