use std::iter::once;

use crate::monkey::Duration;
use crate::monkey::script::state::poll_rate_yield::TimedIterator;
use crate::monkey::script::user::{CursorToken, PreToken, TokenSource, UserState};
use crate::monkey::script::util::vector::Vector;

use plotters::prelude::*;

pub fn run_until<I: TimedIterator>(state: &mut UserState, mut iter: I) -> (bool, Vec<I::Item>) {
    let mut fuel = 10000;
    let mut tokens = vec![];
    while let Some(next) = iter.next(state, Duration::from_millis(2))
        && fuel > 0
    {
        state.handle_timeout(state.now() + Duration::from_millis(2));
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
    let root = BitMapBackend::new(out, (1024, 768)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart = ChartBuilder::on(&root).build_cartesian_2d(
        0..(target.into_coords().0 + 100),
        0..(target.into_coords().1 + 100),
    )?;
    chart.configure_mesh().draw()?;
    chart.draw_series([PathElement::new(
        points.map(Vector::into_coords).collect::<Vec<_>>(),
        RED.mix(0.8),
    )])?;
    chart.draw_series([Rectangle::new(
        [
            (target - error).into_coords(),
            (target + error).into_coords(),
        ],
        GREEN.mix(0.2).filled(),
    )])?;
    root.present().expect("Unable to write result to file");
    Ok(())
}
