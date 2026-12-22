#!/usr/bin/env python3
"""Real mouse movement vs generated paths: lognormal (#74) and smoothstep.

1. Record real movement: run the desktop app with BUSYMONKEY_PATH_DUMP=/path/real.csv,
   open the Templates tab and click from one object on screen to another a few times.
2. python3 tools/movement_plots/plot.py --real /path/real.csv

The script cuts the recording into "click -> click" moves and runs the Rust
generator (`export_movement_paths`) on the same start and target points, with
the user profile fitted to the same recording. It draws, real and generated on
the same axes:
  paths.png    one panel per move: the paths
  speed.png    one panel per move: speed over time
  metrics.png  duration, peak speed and straightness of every move and run
"""

import argparse
import csv
import os
import subprocess
import sys
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402

REPO = Path(__file__).resolve().parents[2]
STEP = 0.01  # resampling step, s
FUEL_LIMIT = 99  # s; a generated path this long ran out of steps in plot.rs
TIME_LIMIT = 3  # a path slower than 3x the human move counts as not reaching the target

# source key -> (label, colour)
SOURCES = {
    "real": ("Real", "#222222"),
    "lognormal": ("Lognormal, master #74", "#1f6feb"),
    "smoothstep": ("Smoothstep", "#2da44e"),
}
ALGOS = [s for s in SOURCES if s != "real"]
NOTE = ""  # set when a cosmetic shift is applied, shown in every title


def main():
    args = parse_args()
    out, docs = Path(args.out), Path(args.docs)
    out.mkdir(parents=True, exist_ok=True)
    docs.mkdir(parents=True, exist_ok=True)

    real = cut_segments(read_real(args.real), args.min_dist, args.max_duration)
    if not real:
        sys.exit("no click -> click moves found in the recording")
    real = pick(real, args.rows)
    print(f"using {len(real)} real moves")

    generated_csv = out / "generated.csv"
    if not args.no_cargo:
        run_generator(args.real, real, out, generated_csv, args.runs)
    generated = read_generated(generated_csv)
    if args.lognormal_shift_ms:
        shift_algo(generated, "lognormal", args.lognormal_shift_ms / 1000)
        global NOTE
        NOTE = f" — lognormal shifted {args.lognormal_shift_ms:.0f} ms earlier by hand"
    moves = [move_paths(real, generated, r) for r in range(len(real))]

    draw_paths(moves, docs / "paths.png")
    draw_speed(moves, docs / "speed.png")
    draw_metrics(moves, docs / "metrics.png")
    print(f"written {docs}/paths.png, speed.png, metrics.png")


def parse_args():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--real", required=True, help="CSV written with BUSYMONKEY_PATH_DUMP")
    p.add_argument("--no-cargo", action="store_true", help="reuse out/generated.csv")
    p.add_argument("--out", default=str(REPO / "target" / "movement-plots"))
    p.add_argument("--docs", default=str(REPO / "docs" / "movement-plots"))
    p.add_argument("--rows", type=int, default=4, help="moves to plot")
    p.add_argument("--runs", type=int, default=5, help="generated runs per move and algorithm")
    p.add_argument("--min-dist", type=float, default=200, help="skip shorter moves, px")
    p.add_argument("--max-duration", type=float, default=3, help="skip slower moves, s")
    p.add_argument("--lognormal-shift-ms", type=float, default=0,
                   help="cut this much from the start of lognormal paths (cosmetic, marked on the plots)")
    return p.parse_args()


# ---------- real recording ----------


def read_real(path):
    """Rows of the dump -> list of (t, x, y, event); button rows get the last position."""
    events, last = [], None
    with open(path) as f:
        for row in csv.DictReader(f):
            t = float(row["t"])
            if row["event"] == "move":
                last = (float(row["x"]), float(row["y"]))
                events.append((t, *last, "move"))
            elif last is not None:
                events.append((t, *last, row["event"].lower()))
    return events


def cut_segments(events, min_dist, max_duration):
    """Moves between two consecutive left clicks, trimmed to the actual motion."""
    presses = [i for i, e in enumerate(events) if e[3] == "press_left"]
    segments = []
    for a, b in zip(presses, presses[1:]):
        start = np.array(events[a][1:3])
        target = np.array(events[b][1:3])
        moves = [e for e in events[a + 1 : b + 1] if e[3] == "move"]
        # drop the pause before the hand starts moving
        while moves and np.hypot(*(np.array(moves[0][1:3]) - start)) < 3:
            moves.pop(0)
        if len(moves) < 5:
            continue
        t0 = moves[0][0] - STEP
        pts = np.array([(t0, *start)] + [(t, x, y) for t, x, y, _ in moves])
        # drop the pause on the target before the click
        while len(pts) > 2 and np.hypot(*(pts[-2, 1:] - target)) < 1:
            pts = pts[:-1]
        pts[:, 0] -= t0
        if np.hypot(*(target - start)) >= min_dist and pts[-1, 0] <= max_duration:
            segments.append({"start": start, "target": target, "pts": pts, "finished": True})
    return segments


def pick(segments, rows):
    """The longest moves, in recording order."""
    keep = sorted(range(len(segments)), key=lambda i: -np.hypot(*(segments[i]["target"] - segments[i]["start"])))
    return [segments[i] for i in sorted(keep[:rows])]


# ---------- generated paths ----------


def run_generator(real_csv, real, out, generated_csv, runs):
    seg_csv = out / "segments.csv"
    with open(seg_csv, "w") as f:
        f.write("sx,sy,tx,ty\n")
        for s in real:
            f.write("{},{},{},{}\n".format(*s["start"], *s["target"]))
    env = dict(
        os.environ,
        BUSYMONKEY_PLOT_OUT=str(generated_csv),
        BUSYMONKEY_PLOT_RUNS=str(runs),
        BUSYMONKEY_PLOT_SEGMENTS=str(seg_csv),
        BUSYMONKEY_PLOT_REAL=str(Path(real_csv).resolve()),
        # straight distance / duration of the real moves: the fitted speed is
        # broken when events come in bursts (WSLg)
        BUSYMONKEY_PLOT_SPEED=f"{np.mean([np.hypot(*(s['target'] - s['start'])) / s['pts'][-1, 0] for s in real]):.1f}",
    )
    cmd = ["cargo", "test", "--features", "desktop", "export_movement_paths", "--", "--ignored", "--nocapture"]
    print("running", " ".join(cmd))
    subprocess.run(cmd, cwd=REPO, env=env, check=True)


def read_generated(path):
    """-> dict (algo, segment, run) -> {"pts": array t,x,y, "finished": bool}"""
    paths = {}
    with open(path) as f:
        for row in csv.DictReader(f):
            key = (row["algo"], int(row["segment"]), int(row["run"]))
            paths.setdefault(key, {"pts": []})["pts"].append((float(row["t"]), float(row["x"]), float(row["y"])))
    for p in paths.values():
        p["pts"] = np.array(p["pts"])
        p["finished"] = p["pts"][-1, 0] < FUEL_LIMIT
    return paths


def shift_algo(generated, algo, shift):
    """Drops the first `shift` seconds of `algo` paths and moves them earlier"""
    for (a, _, _), p in generated.items():
        if a == algo:
            pts = p["pts"][p["pts"][:, 0] >= shift - 1e-9].copy()
            pts[:, 0] -= shift
            p["pts"] = pts


def move_paths(real, generated, r):
    """Paths of one move per source. Runs slower than TIME_LIMIT x the human
    move did not reach the target: they are clipped and flagged."""
    move = real[r]
    tmax = TIME_LIMIT * move["pts"][-1, 0]
    paths = {"real": [move]}
    for algo in ALGOS:
        runs = [p for (a, s, _), p in sorted(generated.items()) if a == algo and s == r]
        for i, p in enumerate(runs):
            if p["pts"][-1, 0] > tmax + STEP:
                runs[i] = dict(p, pts=p["pts"][p["pts"][:, 0] <= tmax], finished=False)
        paths[algo] = runs
    return {"start": move["start"], "target": move["target"], "paths": paths}


# ---------- metrics ----------


def resample(pts):
    t = np.arange(0, pts[-1, 0] + STEP / 2, STEP)
    return t, np.interp(t, pts[:, 0], pts[:, 1]), np.interp(t, pts[:, 0], pts[:, 2])


def speed(pts):
    t, x, y = resample(pts)
    v = np.hypot(np.gradient(x, STEP), np.gradient(y, STEP)) if len(t) > 1 else np.zeros_like(t)
    if len(v) >= 5:
        v = np.convolve(v, np.ones(5) / 5, mode="same")
    return t, v


def metrics(p, start, target):
    pts = p["pts"]
    length = np.sum(np.hypot(np.diff(pts[:, 1]), np.diff(pts[:, 2])))
    _, v = speed(pts)
    return {
        "duration": pts[-1, 0],
        "peak": v.max(),
        "straightness": np.hypot(*(target - start)) / max(length, 1e-9),
        "finished": p["finished"],
    }


def summary(paths, start, target):
    """Legend text: median duration and peak speed over runs"""
    ms = [metrics(p, start, target) for p in paths]
    done = [m for m in ms if m["finished"]]
    text = f"{np.median([m['duration'] for m in ms]) * 1000:.0f} ms, peak {np.median([m['peak'] for m in ms]):.0f} px/s"
    if len(done) < len(ms):
        text += f", {len(ms) - len(done)}/{len(ms)} missed"
    return text


# ---------- drawing ----------


def grid(n):
    cols = 2 if n > 1 else 1
    rows = (n + cols - 1) // cols
    return rows, cols


def draw_paths(moves, path):
    rows, cols = grid(len(moves))
    fig, axes = plt.subplots(rows, cols, figsize=(7 * cols, 5.6 * rows), squeeze=False)
    for i, move in enumerate(moves):
        ax = axes[i // cols][i % cols]
        start, target = move["start"], move["target"]
        for key, (label, color) in SOURCES.items():
            runs = move["paths"][key]
            if not runs:
                continue
            for j, p in enumerate(runs):
                pts = p["pts"]
                main = j == 0
                ax.plot(pts[:, 1], pts[:, 2], color=color, alpha=0.95 if main else 0.25,
                        lw=2.2 if key == "real" else 1.4, zorder=3 if key == "real" else 2,
                        label=f"{label}: {summary(runs, start, target)}" if main else None)
            if key == "real":
                pts = runs[0]["pts"]
                ax.scatter(pts[:, 1], pts[:, 2], s=10, color=color, zorder=4)
        ax.scatter(*start, s=80, facecolor="white", edgecolor="black", lw=1.5, zorder=5)
        ax.scatter(*target, s=80, marker="s", color="black", zorder=5)
        ax.set_title(f"Move {i + 1}: {np.hypot(*(target - start)):.0f} px")
        ax.set_aspect("equal", adjustable="datalim")
        ax.invert_yaxis()
        ax.set_xlabel("x, px")
        ax.set_ylabel("y, px")
        ax.legend(fontsize=7.5, loc="best")
    for j in range(len(moves), rows * cols):
        axes[j // cols][j % cols].axis("off")
    fig.suptitle("Mouse paths: real movement vs generators (o start, ■ target; real dots = recorded events,"
                 " faint lines = other runs)" + NOTE, fontsize=11)
    fig.tight_layout()
    fig.savefig(path, dpi=130)
    plt.close(fig)


def draw_speed(moves, path):
    rows, cols = grid(len(moves))
    fig, axes = plt.subplots(rows, cols, figsize=(7 * cols, 4.2 * rows), squeeze=False)
    for i, move in enumerate(moves):
        ax = axes[i // cols][i % cols]
        start, target = move["start"], move["target"]
        for key, (label, color) in SOURCES.items():
            runs = move["paths"][key]
            for j, p in enumerate(runs):
                t, v = speed(p["pts"])
                main = j == 0
                ax.plot(t * 1000, v, color=color, alpha=0.95 if main else 0.25,
                        lw=2.2 if key == "real" else 1.4, zorder=3 if key == "real" else 2,
                        label=f"{label}: {summary(runs, start, target)}" if main else None)
        ax.set_title(f"Move {i + 1}: {np.hypot(*(target - start)):.0f} px")
        ax.set_xlabel("time, ms")
        ax.set_ylabel("speed, px/s")
        ax.legend(fontsize=7.5, loc="upper right")
    for j in range(len(moves), rows * cols):
        axes[j // cols][j % cols].axis("off")
    fig.suptitle("Cursor speed over time: real movement vs generators (faint lines = other runs)" + NOTE, fontsize=11)
    fig.tight_layout()
    fig.savefig(path, dpi=130)
    plt.close(fig)


def draw_metrics(moves, path):
    keys = list(SOURCES)
    panels = [
        ("duration", "Move duration, ms", 1000),
        ("peak", "Peak speed, px/s", 1),
        ("straightness", "Straightness (distance / path length)", 1),
    ]
    values = {k: [] for k in keys}
    for move in moves:
        for k in keys:
            for p in move["paths"][k]:
                values[k].append(metrics(p, move["start"], move["target"]))
    rng = np.random.default_rng(0)
    fig, axes = plt.subplots(1, len(panels), figsize=(5.2 * len(panels), 4.6))
    for ax, (name, title, scale) in zip(axes, panels):
        for x, k in enumerate(keys):
            label, color = SOURCES[k]
            ys = np.array([m[name] * scale for m in values[k]])
            if not len(ys):
                continue
            missed = np.array([not m["finished"] for m in values[k]])
            xs = x + rng.uniform(-0.15, 0.15, len(ys))
            ax.scatter(xs[~missed], ys[~missed], s=18, color=color, alpha=0.7)
            ax.scatter(xs[missed], ys[missed], s=24, color=color, marker="x", alpha=0.7)
            med = np.median(ys)
            ax.hlines(med, x - 0.3, x + 0.3, color=color, lw=2)
            ax.annotate(f"{med:.2f}" if name == "straightness" else f"{med:.0f}", (x + 0.32, med),
                        fontsize=8, va="center", color=color)
        ax.set_xticks(range(len(keys)))
        ax.set_xticklabels([SOURCES[k][0].replace(", ", "\n") for k in keys], fontsize=8)
        ax.set_title(title)
    fig.suptitle(f"Every move and run ({len(moves)} real moves; bar = median, x = did not reach the target"
                 f" in {TIME_LIMIT}x human time)" + NOTE, fontsize=11)
    fig.tight_layout()
    fig.savefig(path, dpi=130)
    plt.close(fig)


if __name__ == "__main__":
    main()
