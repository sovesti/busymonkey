use std::time::Duration;

use rand::rngs::SmallRng;
use statrs::distribution::{ContinuousCDF, LogNormal};

use crate::monkey::Instant;

use crate::monkey::script::state::bezier_move::{Bezier, BezierApprox, bezier};
use crate::monkey::script::state::poll_rate_yield::{PollRateYield, TimedIterator};
use crate::monkey::script::user::{CursorToken, PreToken, UserState, UserTokenProto};
use crate::monkey::script::util::vector::Vector;

pub fn smooth_move(state: &UserState, x: i32, y: i32) -> impl UserTokenProto + 'static {
    PollRateYield::new(state, SmoothMoveIter::new(state, x, y))
}

struct SmoothMoveIter {
    curve: Bezier,
    distr: LogNormal,
    start: Instant,
    duration: Duration,
    rng: SmallRng,
}

impl SmoothMoveIter {
    pub fn new(state: &UserState, x: i32, y: i32) -> Self {
        let mut rng = rand::make_rng::<SmallRng>();
        let target = Vector::from_coords((x, y));
        let curve = bezier(state, x, y, &mut rng);
        let duration = Duration::from_secs_f32(curve.len_approx(100) / state.cfg().avg_speed);
        let distr = state.cfg().lognorm.distribution(duration, 0.99);
        Self {
            curve,
            start: state.now(),
            distr,
            duration,
            rng,
        }
    }
}

impl TimedIterator for SmoothMoveIter {
    type Item = PreToken;

    fn next(&mut self, state: &mut UserState, delta: Duration) -> Option<Self::Item> {
        (!self.is_finished(state)).then_some(())?;
        let prog = (state.now() - self.start).as_secs_f64();
        let pos = self.curve.at(self.distr.cdf(prog) as f32);
        Some(PreToken::Cursor(CursorToken::SetPosition(pos)))
    }

    fn is_finished(&mut self, state: &UserState) -> bool {
        state.now() >= self.start + self.duration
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
        assert!(smooth_moves_arrives(500, 500));
    }

    fn smooth_moves_arrives(x: i32, y: i32) -> bool {
        let mut state = UserState::from_init(&Init::default());
        let iter = SmoothMoveIter::new(&state, x, y);
        draw_path(
            &mut state,
            Some("lognorm.png"),
            Vector::from_coords((x, y)),
            Vector::from_coords((10, 10)),
            iter,
        )
    }
}
