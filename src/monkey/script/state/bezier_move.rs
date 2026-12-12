use std::time::Duration;

use rand::RngExt;
use rand::rngs::SmallRng;

use crate::monkey::Instant;

use crate::monkey::script::user::UserCfg;
use crate::monkey::script::{
    state::poll_rate_yield::{PollRateYield, TimedIterator},
    user::{CursorState, CursorToken, PreToken, UserState, UserTokenProto},
    util::vector::Vector,
};

pub fn smooth_move(
    state: &UserState,
    x: i32,
    y: i32,
) -> impl UserTokenProto + 'static {
    PollRateYield::new(state, SmoothMoveIter::new(state, x, y))
}

pub(super) struct SmoothMoveIter {
    bezier: Bezier,
    shift: f32,
    start: Instant,
    duration: Duration,
    rng: SmallRng,
}

struct Bezier {
    p0: Vector,
    p1: Vector,
    p2: Vector,
    p3: Vector,
}

impl Bezier {
    fn at(&self, t: f32) -> Vector {
        let ot = 1f32 - t;
        self.p0 * ot.powi(3)
            + self.p1 * ot.powi(2) * t * 3f32
            + self.p2 * ot * t.powi(2) * 3f32
            + self.p3 * t.powi(3)
    }
}

// progress along the path
//
// progress(0) = 0, progress(1) = 1, derivatives at 0 and 1 are zero
fn progress(x: f32) -> f32 {
    // formula was revealed to me in the state of higher consciousness
    //-4.0 * x.powi(5) + 15.0 * x.powi(4) - 20.0 * x.powi(3) + 10.0 * x.powi(2)
    let m1 = 4.4f32;
    let m2 = 3f32;
    let pw = 12f32;
    let c = 0.8f32;
    let bell1 = |x: f32| 1f32 - (-m1 * x.powi(2)).exp();
    let bell2 = |x: f32| 1f32 - (-m2 * x.powf(pw)).exp();
    let fun = |x: f32| c * bell1(x) + (1.0 - c) * bell2(x);
    fun(x) / fun(1.0)
}

// used to jitter proggress along the path
//
// a is shift value, x is progress
//
// \forall a: shift(1, a) = 1, so shift is allowed to be nonzero at the end of the path
fn shift(x: f32, a: f32) -> f32 {
    // common sense
    ((a * x).exp() - 1.0) / (a.exp() - 1.0)
}

// distance to movement duration, to comply with Fitts's Law
fn fitts(x: f32, cfg: &UserCfg) -> Duration {
    // formula pulled from ass
    Duration::from_secs_f32(0.8 + (x + 1.0).log2() * 300.0 * cfg.avg_speed)
}

impl SmoothMoveIter {
    pub fn new(state: &UserState, x: i32, y: i32) -> Self {
        let target = Vector::from_coords((x, y));
        let start = state.now();
        let pos = state.cursor_actual().pos;
        let offset = target - pos;
        let duration = Duration::from_secs_f32(offset.len() / state.cfg().avg_speed);
        let mut rng = rand::make_rng::<SmallRng>();
        let mxdev = offset.rotate((1f32).asin()) * 0.3;
        let o1 = rng.random_range(-1.0..1.0);
        let o2 = (offset * rng.random_range(0f32..1f32) * 0.3).rotate(rng.random_range(0.0..4.0 * (1f32).asin()));
        let p1 = pos + offset / 3.0 + mxdev * o1;
        let p2 = target + o2;
        let bezier = Bezier { p0: pos, p1, p2, p3: target };
        let shift = 0f32;
        Self {
            bezier,
            shift,
            start,
            duration,
            rng,
        }
    }
}

impl TimedIterator for SmoothMoveIter {
    type Item = PreToken;

    fn next(&mut self, state: &mut UserState, delta: Duration) -> Option<Self::Item> {
        (!self.is_finished(state)).then_some(())?;
        let now = state.now();
        let mx_shift_change = delta.as_secs_f32() * 1.5;
        self.shift += self.rng.random_range(-mx_shift_change..mx_shift_change);
        let prog = (now - self.start).as_secs_f32() / self.duration.as_secs_f32();
        let al = shift(progress(prog), self.shift);
        let pos = self.bezier.at(al);
        Some(PreToken::Cursor(CursorToken::SetPosition(pos)))
    }

    fn is_finished(&mut self, state: &UserState) -> bool {
        state.now() >= self.start + self.duration
    }
}
