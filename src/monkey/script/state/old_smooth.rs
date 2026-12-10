use std::collections::VecDeque;
use std::time::Duration;

use crate::monkey::script::user::{CursorToken, PreToken, UserTokenProto};
use crate::monkey::{Instant, script::user::UserState};
use enigo::{Mouse, agent::Token};
use rand::{RngExt, rngs::ThreadRng};

use crate::monkey::script::state::poll_rate_yield::{PollRateYield, TimedIterator};
use crate::monkey::script::util::vector::Vector;

pub fn smooth_move(
    user: &UserState,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> impl UserTokenProto + 'static {
    PollRateYield::new(
        user,
        SmoothMoveIter::new(
            user,
            (Vector::from_coords((x, y)) + Vector::from_coords((x + w, y + h))) / 2f32,
            (Vector::from_coords((w, h))) / 2f32,
        ),
    )
}

struct TimeBuf<T: Clone> {
    max: Duration,
    total: Duration,
    buf: VecDeque<(T, Duration)>,
}

impl<T: Clone> TimeBuf<T> {
    fn new(max: Duration) -> Self {
        Self {
            max,
            total: Duration::default(),
            buf: VecDeque::default(),
        }
    }

    fn push(&mut self, obj: T, dur: Duration) {
        self.buf.push_front((obj, dur));
        self.total += dur;
        while self.total > self.max {
            if let Some((_, last)) = self.buf.pop_back() {
                self.total -= last;
            } else {
                break;
            }
        }
    }

    fn back(&mut self) -> Option<T> {
        self.buf.back().map(|(obj, _)| obj.clone())
    }
}

struct SmoothMoveIter {
    target: Vector,
    gate: Vector,
    rng: ThreadRng,
    vel: Vector,
    cur: Vector,
    pos_buf: TimeBuf<(Vector, Vector)>,
}

impl SmoothMoveIter {
    pub fn new(user: &UserState, target: Vector, gate: Vector) -> Self {
        Self {
            target,
            gate,
            rng: rand::rng(),
            vel: user.cursor_actual().vel,
            cur: user.cursor_actual().pos,
            pos_buf: TimeBuf::new(user.cfg().reaction_time),
        }
    }
}

impl TimedIterator for SmoothMoveIter {
    type Item = PreToken;

    fn next(&mut self, state: &mut UserState, delta: Duration) -> Option<Self::Item> {
        if self.is_finished(state) {
            return None;
        }
        let dt = delta.as_secs_f32();
        let mxdv = state.cfg().max_acceleration() * dt;
        let (seen_pos, seen_vel) = self.pos_buf.back().unwrap_or((self.cur, self.vel));
        let off = self.target - seen_pos;
        let mut dv = off.unit() * seen_vel.dot(off.unit()) - seen_vel;
        dv *= 0.25f32;
        dv = dv.clamp_len(mxdv);
        dv += off.clamp_len((mxdv * mxdv - dv.sqlen()).clamp(0f32, mxdv * mxdv).sqrt());
        let proximity = off.len().clamp(0f32, 500f32) / 500f32;

        dv = dv.rotate(self.rng.random_range(-0.4 * proximity..0.4 * proximity));
        self.vel += dv;
        self.vel = self.vel.clamp_len(state.cfg().max_speed * proximity);
        self.cur += self.vel * dt;
        let (dx, dy) = self.cur.into_coords();
        self.pos_buf.push((self.cur, self.vel), delta);
        Some(PreToken::Cursor(CursorToken::SetPosition(self.cur)))
    }

    fn is_finished(&mut self, state: &UserState) -> bool {
        let offset = self.target - self.cur;
        offset.0.abs() <= self.gate.0 && offset.1.abs() <= self.gate.1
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
        smooth_moves_arrives(
            Vector::from_coords((500, 500)),
            Vector::from_coords((10, 10)),
        );
    }

    #[test]
    fn arrives_at_point() {
        smooth_moves_arrives(Vector::from_coords((500, 500)), Vector::from_coords((1, 1)));
    }

    fn smooth_moves_arrives(target: Vector, error: Vector) {
        let mut state = UserState::from_init(&Init::default());
        let iter = SmoothMoveIter::new(&state, target, error);
        assert!(draw_path(
            &mut state,
            Some("smooth_2ms_ms.png"),
            target,
            error,
            iter
        ));
    }
}
