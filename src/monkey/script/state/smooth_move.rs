use std::time::Duration;

use crate::monkey::Instant;

use crate::monkey::script::{
    state::poll_rate_yield::{PollRateYield, TimedIterator},
    user::{CursorState, CursorToken, PreToken, UserState, UserTokenProto},
    util::vector::Vector,
};

pub fn smooth_move(state: &UserState, x: i32, y: i32) -> impl UserTokenProto + 'static {
    PollRateYield::new(state, SmoothMoveIter::new(state, x, y))
}

pub(super) struct SmoothMoveIter {
    target: Vector,
    start: (Instant, Vector),
    duration: Duration,
}

fn smoothstep(x: f32) -> f32 {
    3f32 * x * x - 2f32 * x * x * x
}

impl SmoothMoveIter {
    pub fn new(state: &UserState, x: i32, y: i32) -> Self {
        let target = Vector::from_coords((x, y));
        let start = (state.now(), state.cursor_actual().pos);
        let duration = Duration::from_secs_f32((target - start.1).len() / state.cfg().avg_speed);
        Self {
            target,
            start,
            duration,
        }
    }
}

impl TimedIterator for SmoothMoveIter {
    type Item = PreToken;

    fn next(&mut self, state: &mut UserState, _delta: Duration) -> Option<Self::Item> {
        (!self.is_finished(state)).then_some(())?;
        let now = state.now();
        let progress = (now - self.start.0).as_secs_f32() / self.duration.as_secs_f32();
        let al = smoothstep(progress);
        let pos = self.start.1 * (1f32 - al) + self.target * al;
        Some(PreToken::Cursor(CursorToken::SetPosition(pos)))
    }

    fn is_finished(&mut self, state: &UserState) -> bool {
        state.now() >= self.start.0 + self.duration
    }
}

#[cfg(test)]
mod test {
    use super::SmoothMoveIter;
    use crate::monkey::script::state::test::draw_path;
    use crate::monkey::script::user::{FromInit, Init, UserState};
    use crate::monkey::script::util::vector::Vector;

    #[test]
    fn arrives_at_target() {
        smooth_moves_arrives(500, 500);
    }

    fn smooth_moves_arrives(x: i32, y: i32) {
        let mut state = UserState::from_init(&Init::default());
        let iter = SmoothMoveIter::new(&state, x, y);
        assert!(draw_path(
            &mut state,
            None,
            Vector::from_coords((x, y)),
            Vector::zero(),
            iter
        ));
    }
}
