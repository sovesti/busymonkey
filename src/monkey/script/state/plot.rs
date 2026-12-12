//! Exports generated cursor paths to CSV, to compare them with real movement.
//!
//! Run with
//! `cargo test --features desktop export_movement_paths -- --ignored --nocapture`.
//! Plot the CSV with `tools/movement_plots/plot.py`.
//!
//! Environment variables:
//! - `BUSYMONKEY_PLOT_SEGMENTS`: CSV with `sx,sy,tx,ty` rows (start and target).
//!   Defaults to a few fixed moves.
//! - `BUSYMONKEY_PLOT_OUT`: output CSV, default `target/movement-plots/generated.csv`.
//! - `BUSYMONKEY_PLOT_RUNS`: runs per algorithm and segment, default 3.
//! - `BUSYMONKEY_PLOT_SPEED`: average user speed in px/s, default from `UserProfile`.

use std::fmt::Write as _;
use std::path::PathBuf;

use crate::monkey::profile::{MonkeyProfile, UserProfile};
use crate::monkey::script::state::poll_rate_yield::TimedIterator;
use crate::monkey::script::state::test::{run_until, token_position};
use crate::monkey::script::state::{bezier_move, old_smooth, smooth_move};
use crate::monkey::script::user::{CursorState, FromInit, Init, PreToken, UserCfg, UserState};
use crate::monkey::script::util::vector::Vector;

/// Half size of the target rectangle for the physics algorithm, which stops
/// once the cursor gets inside it
const GATE: Vector = Vector(10.0, 10.0);

const DEFAULT_SEGMENTS: [(f32, f32, f32, f32); 4] = [
    (200.0, 800.0, 900.0, 250.0),
    (300.0, 200.0, 1100.0, 700.0),
    (1000.0, 300.0, 400.0, 500.0),
    (600.0, 900.0, 700.0, 150.0),
];

#[test]
#[ignore = "writes CSV for tools/movement_plots, run manually"]
fn export_movement_paths() {
    let segments = segments();
    let runs: usize = env("BUSYMONKEY_PLOT_RUNS").map_or(3, |v| v.parse().unwrap());
    let cfg = cfg();
    let mut csv = String::from("algo,segment,run,t,x,y,tx,ty\n");
    for (segment, &(start, target)) in segments.iter().enumerate() {
        for run in 0..runs {
            for (algo, path) in [
                ("bezier", bezier(cfg, start, target)),
                ("physics", physics(cfg, start, target)),
                ("smoothstep", smoothstep(cfg, start, target)),
            ] {
                for (t, pos) in path {
                    writeln!(
                        csv,
                        "{algo},{segment},{run},{t:.4},{:.2},{:.2},{},{}",
                        pos.0, pos.1, target.0, target.1
                    )
                    .unwrap();
                }
            }
        }
    }
    let out = env("BUSYMONKEY_PLOT_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/movement-plots/generated.csv"));
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::write(&out, csv).unwrap();
    println!("wrote {} segments to {}", segments.len(), out.display());
}

/// PR #64: cubic Bezier curve with a jittered progress along it
fn bezier(cfg: UserCfg, start: Vector, target: Vector) -> Vec<(f32, Vector)> {
    let (x, y) = target.into_coords();
    trace(cfg, start, |state| bezier_move::SmoothMoveIter::new(state, x, y))
}

/// PR #63: acceleration, reaction delay and random rotation of velocity
fn physics(cfg: UserCfg, start: Vector, target: Vector) -> Vec<(f32, Vector)> {
    trace(cfg, start, |state| old_smooth::SmoothMoveIter::new(state, target, GATE))
}

/// master: straight line with smoothstep easing
fn smoothstep(cfg: UserCfg, start: Vector, target: Vector) -> Vec<(f32, Vector)> {
    let (x, y) = target.into_coords();
    trace(cfg, start, |state| smooth_move::SmoothMoveIter::new(state, x, y))
}

/// Runs `iter` from `start` without a real mouse, returns `(seconds, position)`
fn trace<I, F>(cfg: UserCfg, start: Vector, make: F) -> Vec<(f32, Vector)>
where
    I: TimedIterator<Item = PreToken>,
    F: FnOnce(&UserState) -> I,
{
    let mut init = Init {
        cfg,
        ..Init::default()
    };
    init.snap.cursor = CursorState {
        pos: start,
        vel: Vector::zero(),
    };
    let mut state = UserState::from_init(&init);
    let iter = make(&state);
    let (finished, tokens) = run_until(&mut state, iter);
    if !finished {
        eprintln!("WARNING: path from {start:?} did not finish, truncated");
    }
    let dt = cfg.poll_rate.as_secs_f32();
    std::iter::once((0.0, start))
        .chain(
            tokens
                .iter()
                .filter_map(token_position)
                .enumerate()
                .map(|(i, pos)| ((i + 1) as f32 * dt, pos)),
        )
        .collect()
}

fn cfg() -> UserCfg {
    let mut profile = MonkeyProfile::default();
    if let Some(speed) = env("BUSYMONKEY_PLOT_SPEED") {
        let default = UserProfile::default();
        profile.calculate_user_profile(&UserProfile::new(
            speed.parse().unwrap(),
            default.acceleration,
        ));
    }
    UserCfg::from_profile(profile)
}

fn segments() -> Vec<(Vector, Vector)> {
    let Some(path) = env("BUSYMONKEY_PLOT_SEGMENTS") else {
        return DEFAULT_SEGMENTS
            .iter()
            .map(|&(sx, sy, tx, ty)| (Vector(sx, sy), Vector(tx, ty)))
            .collect();
    };
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let v: Vec<f32> = line.split(',').map(|x| x.trim().parse().unwrap()).collect();
            (Vector(v[0], v[1]), Vector(v[2], v[3]))
        })
        .collect()
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}
