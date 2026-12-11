use std::iter::once;

use crate::monkey::Duration;
use crate::monkey::script::state::poll_rate_yield::TimedIterator;
use crate::monkey::script::user::{CursorToken, PreToken, TokenSource, UserState};
use crate::monkey::script::util::vector::Vector;

use plotters::prelude::*;

pub fn run_until<I: TimedIterator>(state: &mut UserState, mut iter: I) -> (bool, Vec<I::Item>) {
    let mut fuel = 10000;
    let mut tokens = vec![];
    while let Some(next) = iter.next(state, state.cfg().poll_rate)
        && fuel > 0
    {
        state.handle_timeout(state.now() + state.cfg().poll_rate);
        tokens.push(next);
        fuel -= 1;
    }
    (fuel > 0, tokens)
}

pub fn draw_path<I: TimedIterator<Item = PreToken>>(
    state: &mut UserState,
    path: Option<&str>,
    target: Vector,
    error: Vector,
    mut iter: I,
) -> bool {
    let (result, points) = run_until(state, iter);
    if let Some(path) = path {
        draw(
            path,
            target,
            error,
            points.iter().filter_map(token_position),
        )
        .unwrap()
    }
    result
}

pub fn token_position(token: &PreToken) -> Option<Vector> {
    if let PreToken::Cursor(CursorToken::SetPosition(next)) = token {
        Some(*next)
    } else {
        None
    }
}

pub fn draw(
    out: &str,
    target: Vector,
    error: Vector,
    points: impl Iterator<Item = Vector>,
) -> anyhow::Result<()> {
    let root = BitMapBackend::new(out, (1024, 1024)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart =
        ChartBuilder::on(&root).build_cartesian_2d(0.0..target.0 + 50.0, 0.0..target.1 + 50.0)?;
    chart.configure_mesh().draw()?;
    chart.draw_series([path(points)])?;
    chart.draw_series([target_rect(target, error)])?;
    root.present().expect("Unable to write result to file");
    Ok(())
}

fn path(points: impl Iterator<Item = Vector>) -> PathElement<(f32, f32)> {
    PathElement::new(points.map(|v| (v.0, v.1)).collect::<Vec<_>>(), RED.mix(0.8))
}

fn target_rect(target: Vector, error: Vector) -> Rectangle<(f32, f32)> {
    Rectangle::new(
        [
            ((target - error).0, (target - error).1),
            ((target + error).0, (target + error).1),
        ],
        GREEN.mix(0.2).filled(),
    )
}
