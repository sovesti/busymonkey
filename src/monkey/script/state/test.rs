use std::iter::once;

use crate::monkey::Duration;
use crate::monkey::script::state::poll_rate_yield::TimedIterator;
use crate::monkey::script::user::{CursorToken, PreToken, TokenSource, UserState};
use crate::monkey::script::util::vector::Vector;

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
