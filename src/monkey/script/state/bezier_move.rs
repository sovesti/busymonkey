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

pub fn smooth_move(state: &UserState, x: i32, y: i32) -> impl UserTokenProto + 'static {
    PollRateYield::new(state, SmoothMoveIter::new(state, x, y))
}

pub(super) struct SmoothMoveIter {
    bezier: Bezier,
    shift: f32,
    start: Instant,
    duration: Duration,
    rng: SmallRng,
}

#[derive(Clone, Copy)]
pub struct Bezier {
    p0: Vector,
    p1: Vector,
    p2: Vector,
    p3: Vector,
}

impl Bezier {
    pub fn approx(&self, accuracy: usize) -> BezierApprox {
        let step = 1.0 / accuracy as f32;
        let points: Vec<_> = (0..=accuracy).map(|i| self.at(i as f32 * step)).collect();
        let mut curve = CurveTopography::new(&points);
        let len = curve.len;
        let lens: Vec<_> = (0..=accuracy)
            .map(|i| i as f32 / accuracy as f32 * len)
            .map(move |target| curve.step_along_curve(target))
            .map(|step| step / accuracy as f32)
            .collect();
        BezierApprox {
            curve: *self,
            lens,
            total: len,
        }
    }

    fn at(&self, t: f32) -> Vector {
        let ot = 1f32 - t;
        self.p0 * ot.powi(3)
            + self.p1 * ot.powi(2) * t * 3f32
            + self.p2 * ot * t.powi(2) * 3f32
            + self.p3 * t.powi(3)
    }
}

#[derive(Default)]
struct CurveTopography {
    segments: Vec<f32>,
    len: f32,
    cursor: usize,
    sum: f32,
}

impl CurveTopography {
    fn new(points: &[Vector]) -> Self {
        let segments: Vec<_> = points
            .iter()
            .zip(points.iter().skip(1))
            .map(|(&from, &to)| (to - from).len())
            .collect();
        Self {
            len: segments.iter().sum::<f32>(),
            segments,
            ..Default::default()
        }
    }

    fn step_along_curve(&mut self, target: f32) -> f32 {
        while self.not_at_the_end() && self.sum + self.segment() < target {
            self.advance();
        }
        self.cursor as f32 + (target - self.sum) / self.segment()
    }

    fn not_at_the_end(&mut self) -> bool {
        self.cursor < self.segments.len() - 1
    }

    fn advance(&mut self) {
        self.sum += self.segment();
        self.cursor += 1;
    }

    fn segment(&self) -> f32 {
        self.segments[self.cursor]
    }
}

pub struct BezierApprox {
    curve: Bezier,
    pub lens: Vec<f32>,
    total: f32,
}

impl BezierApprox {
    pub fn at(&self, t: f32) -> Vector {
        let n = (self.lens.len() - 1) as f32;
        let i = ((t * n).floor() as usize).clamp(0, self.lens.len() - 2);
        let a = t * n - i as f32;
        self.curve
            .at(self.lens[i] * (1.0 - a) + self.lens[i + 1] * a)
    }

    pub fn total(&self) -> f32 {
        self.total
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
        let mut rng = rand::make_rng::<SmallRng>();
        let bezier = bezier(state, x, y, &mut rng);
        let duration = Duration::from_secs_f32(bezier.approx(100).total() / state.cfg().avg_speed);
        Self {
            bezier,
            shift: 0f32,
            start: state.now(),
            duration,
            rng,
        }
    }
}

pub fn bezier(state: &UserState, x: i32, y: i32, rng: &mut SmallRng) -> Bezier {
    let target = Vector::from_coords((x, y));
    let pos = state.cursor_actual().pos;
    let offset = target - pos;
    let mxdev = offset.rotate((1f32).asin()) * 0.3;
    let o1 = rng.random_range(-1.0..1.0);
    let o2 = (offset * rng.random_range(0f32..1f32) * 0.3)
        .rotate(rng.random_range(0.0..4.0 * (1f32).asin()));
    Bezier {
        p0: pos,
        p1: pos + offset / 3.0 + mxdev * o1,
        p2: target + o2,
        p3: target,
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
