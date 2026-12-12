#!/usr/bin/env python3
"""Plots real mouse movement next to generated paths (PR #63, PR #64, master).

1. Record real movement: run the desktop app with BUSYMONKEY_PATH_DUMP=/path/real.csv,
   open the Templates tab and click from one object on screen to another a few times.
2. python3 tools/movement_plots/plot.py --real /path/real.csv

The script cuts the recording into "click -> click" moves, runs the Rust generator
(`cargo test --features desktop export_movement_paths -- --ignored`) on the same
start and target points and draws:
  paths.png  rows = moves, columns = real / Bezier / physics / smoothstep;
             dots every 10 ms, so dense dots mean slow movement
  speed.png  speed over normalised time of every move, one panel per source
Without --real only the generated paths are drawn, on fixed default moves.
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
GATE = 10  # half size of the target box, px (GATE in plot.rs)
FUEL_LIMIT = 99  # s; a generated path this long ran out of steps in plot.rs
TIME_LIMIT = 3  # a path slower than 3x the reference move counts as not reaching the target

SURFACE = "#ffffff"
INK = "#191919"
INK_2 = "#666666"
GRID = "#e7e7e7"
AXIS = "#c2c2c2"

# source key -> (column title, colour). Real is the reference, drawn in ink;
# algorithms take categorical slots 1-3 in fixed order.
SOURCES = {
    "real": ("Real (human)", INK),
    "bezier": ("Bezier curve — PR #64", "#257de0"),
    "physics": ("Acceleration physics — PR #63", "#f47230"),
    "smoothstep": ("Straight smoothstep — master", "#00b894"),
}


def main():
    args = parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)

    real = []
    if args.real:
        real = cut_segments(read_real(args.real), args.min_dist, args.max_duration)
        if not real:
            sys.exit("no click -> click moves found in the recording")
        real = pick(real, args.rows)
        print(f"using {len(real)} real moves")

    generated_csv = Path(args.generated) if args.generated else out / "generated.csv"
    if not args.no_cargo:
        run_generator(real, out, generated_csv, args.runs)
    generated = read_generated(generated_csv)

    rows = len(real) if real else min(args.rows, len({seg for _, seg, _ in generated}))
    sources = (["real"] if real else []) + [s for s in SOURCES if s != "real"]
    draw_paths(real, generated, rows, sources, out / "paths.png")
    draw_speed(real, generated, rows, sources, out / "speed.png")
    print(f"wrote {out / 'paths.png'} and {out / 'speed.png'}")


def parse_args():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--real", help="CSV written with BUSYMONKEY_PATH_DUMP")
    p.add_argument("--generated", help="use this generated CSV instead of out/generated.csv")
    p.add_argument("--no-cargo", action="store_true", help="do not run the Rust generator")
    p.add_argument("--out", default=str(REPO / "target" / "movement-plots"))
    p.add_argument("--rows", type=int, default=4, help="moves to plot")
    p.add_argument("--runs", type=int, default=3, help="generated runs per move and algorithm")
    p.add_argument("--min-dist", type=float, default=200, help="skip shorter moves, px")
    p.add_argument("--max-duration", type=float, default=3, help="skip slower moves, s")
    return p.parse_args()


# ---------- real recording ----------


def read_real(path):
    """Rows of the dump -> list of (t, x, y, event); press rows get the last position."""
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
            segments.append({"start": start, "target": target, "pts": pts})
    return segments


def pick(segments, rows):
    """The longest moves, in recording order."""
    keep = sorted(range(len(segments)), key=lambda i: -np.hypot(*(segments[i]["target"] - segments[i]["start"])))
    return [segments[i] for i in sorted(keep[:rows])]


# ---------- generated paths ----------


def run_generator(real, out, generated_csv, runs):
    env = dict(os.environ, BUSYMONKEY_PLOT_OUT=str(generated_csv), BUSYMONKEY_PLOT_RUNS=str(runs))
    if real:
        seg_csv = out / "segments.csv"
        with open(seg_csv, "w") as f:
            f.write("sx,sy,tx,ty\n")
            for s in real:
                f.write("{},{},{},{}\n".format(*s["start"], *s["target"]))
        env["BUSYMONKEY_PLOT_SEGMENTS"] = str(seg_csv)
        # generators use straight distance / duration as the user's average speed
        speed = np.mean([np.hypot(*(s["target"] - s["start"])) / s["pts"][-1, 0] for s in real])
        env["BUSYMONKEY_PLOT_SPEED"] = f"{speed:.1f}"
        print(f"average real speed {speed:.0f} px/s")
    cmd = ["cargo", "test", "--features", "desktop", "export_movement_paths", "--", "--ignored", "--nocapture"]
    print("running", " ".join(cmd))
    subprocess.run(cmd, cwd=REPO, env=env, check=True)


def read_generated(path):
    """-> dict (algo, segment, run) -> {"pts": array t,x,y, "target": array}"""
    paths = {}
    with open(path) as f:
        for row in csv.DictReader(f):
            key = (row["algo"], int(row["segment"]), int(row["run"]))
            p = paths.setdefault(key, {"pts": [], "target": np.array([float(row["tx"]), float(row["ty"])])})
            p["pts"].append((float(row["t"]), float(row["x"]), float(row["y"])))
    for p in paths.values():
        p["pts"] = np.array(p["pts"])
        # the generator gives up after 10000 steps of 10 ms
        p["finished"] = p["pts"][-1, 0] < FUEL_LIMIT
    return paths


def runs_of(generated, algo, seg):
    return [p for (a, s, _), p in sorted(generated.items()) if a == algo and s == seg]


def row_paths(real, generated, r, sources):
    """Paths of one move per source. Runs that did not reach the target within
    TIME_LIMIT times the reference duration (the human move, or the median
    generated one without a recording) are clipped to it and flagged."""
    paths = {"real": [real[r]]} if real else {}
    for algo in sources:
        if algo != "real":
            paths[algo] = runs_of(generated, algo, r)
    if real:
        ref = real[r]["pts"][-1, 0]
    else:
        ref = float(np.median([p["pts"][-1, 0] for ps in paths.values() for p in ps if p["finished"]] or [1.0]))
    tmax = TIME_LIMIT * ref
    for ps in paths.values():
        for i, p in enumerate(ps):
            if p["pts"][-1, 0] > tmax + STEP:
                ps[i] = dict(p, pts=p["pts"][p["pts"][:, 0] <= tmax], clipped=tmax)
    return paths


# ---------- drawing ----------


def resample(pts):
    t = np.arange(0, pts[-1, 0] + STEP / 2, STEP)
    return t, np.interp(t, pts[:, 0], pts[:, 1]), np.interp(t, pts[:, 0], pts[:, 2])


def style(ax):
    ax.set_facecolor(SURFACE)
    ax.grid(True, color=GRID, linewidth=0.6)
    ax.set_axisbelow(True)
    for side in ax.spines.values():
        side.set_color(AXIS)
    ax.tick_params(colors=INK_2, labelsize=8, length=0)


def draw_paths(real, generated, rows, sources, path):
    cols = len(sources)
    fig, axes = plt.subplots(rows, cols, figsize=(3.4 * cols, 3.2 * rows), squeeze=False, facecolor=SURFACE)
    for r in range(rows):
        paths = row_paths(real, generated, r, sources)
        start = paths[sources[0]][0]["pts"][0, 1:]
        target = paths[sources[-1]][0]["target"]
        allpts = np.vstack([p["pts"][:, 1:] for ps in paths.values() for p in ps])
        lo, hi = allpts.min(0), allpts.max(0)
        pad = 0.08 * (hi - lo).max() + 20
        span = (hi - lo).max() / 2 + pad
        mid = (lo + hi) / 2
        for c, algo in enumerate(sources):
            ax = axes[r][c]
            style(ax)
            title, color = SOURCES[algo]
            for i, p in enumerate(paths[algo]):
                _, x, y = resample(p["pts"])
                if i == 0:
                    ax.plot(x, y, color=color, linewidth=1, alpha=0.35)
                    ax.scatter(x, y, s=7, color=color, edgecolors=SURFACE, linewidths=0.4, zorder=3)
                else:
                    ax.plot(x, y, color=color, linewidth=1, alpha=0.25)
            ax.add_patch(plt.Rectangle(target - GATE, 2 * GATE, 2 * GATE, color="#008a17", alpha=0.25, zorder=1))
            ax.scatter(*start, s=40, facecolors=SURFACE, edgecolors=INK, linewidths=1.2, zorder=4)
            ax.set_xlim(mid[0] - span, mid[0] + span)
            ax.set_ylim(mid[1] + span, mid[1] - span)  # screen y grows downwards
            ax.set_aspect("equal")
            failed = [p for p in paths[algo] if "clipped" in p]
            if failed:
                ax.text(
                    0.03, 0.03,
                    f"{len(failed)}/{len(paths[algo])} runs did not reach target\nin {failed[0]['clipped']:.1f} s (3× human time)",
                    transform=ax.transAxes, color=INK, fontsize=8, va="bottom",
                    bbox=dict(facecolor=SURFACE, edgecolor=AXIS, boxstyle="round,pad=0.3"),
                )
            if r == 0:
                ax.set_title(title, color=INK, fontsize=11, pad=8)
    fig.text(
        0.5, 0.005,
        "○ start   ■ target   dots every 10 ms (dense = slow)   faint lines: other random runs",
        ha="center", color=INK_2, fontsize=9,
    )
    fig.tight_layout(rect=(0, 0.02, 1, 1))
    fig.savefig(path, dpi=160)
    plt.close(fig)


def speed_profile(pts):
    t, x, y = resample(pts)
    v = np.hypot(np.gradient(x, STEP), np.gradient(y, STEP))
    if len(v) >= 5:
        v = np.convolve(v, np.ones(5) / 5, mode="same")
    return t / t[-1], v


def draw_speed(real, generated, rows, sources, path):
    cols = len(sources)
    fig, axes = plt.subplots(1, cols, figsize=(3.4 * cols, 3), sharey=True, squeeze=False, facecolor=SURFACE)
    for c, algo in enumerate(sources):
        ax = axes[0][c]
        style(ax)
        title, color = SOURCES[algo]
        failed = 0
        for r in range(rows):
            p = row_paths(real, generated, r, sources)[algo][0]
            failed += "clipped" in p
            ax.plot(*speed_profile(p["pts"]), color=color, linewidth=1.5, alpha=0.8)
        if failed:
            ax.text(
                0.97, 0.95, f"{failed}/{rows} moves did not reach target in 3× human time",
                transform=ax.transAxes, color=INK, fontsize=8, ha="right", va="top",
                bbox=dict(facecolor=SURFACE, edgecolor=AXIS, boxstyle="round,pad=0.3"),
            )
        ax.set_title(title, color=INK, fontsize=11, pad=8)
        ax.set_xlabel("time / move duration", color=INK_2, fontsize=9)
        if c == 0:
            ax.set_ylabel("speed, px/s", color=INK_2, fontsize=9)
    fig.tight_layout()
    fig.savefig(path, dpi=160)
    plt.close(fig)


if __name__ == "__main__":
    main()
