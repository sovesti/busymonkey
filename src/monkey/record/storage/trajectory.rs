use std::time::Duration;

use crate::monkey::model::{Coordinate, TimedToken, Token};
use crate::monkey::profile::lognormal::LogNormalProfile;
use crate::monkey::profile::{CalculateUserProfile, UserProfile};
use crate::monkey::script::util::vector::Vector;

fn polling_rate(positions: &[TimedPosition]) -> Option<Duration> {
    let mut diffs = map_pairs(positions, |prev, next| prev.interval(*next));
    diffs.sort();
    diffs.get(diffs.len() / 2).copied().flatten()
}

pub struct Trajectories {
    rate: Duration,
    trajectories: Vec<Trajectory>,
}

impl Trajectories {
    pub fn from_positions(positions: &[TimedPosition]) -> Self {
        let init = Self::new(polling_rate(positions));
        positions.iter().fold(init, Self::push)
    }

    fn new(rate: Option<Duration>) -> Self {
        Self {
            rate: rate.unwrap_or(Duration::from_millis(10)),
            trajectories: vec![Trajectory::default()],
        }
    }

    fn push(mut self, position: &TimedPosition) -> Self {
        if !self.last().covers(*position, self.rate) {
            self.trajectories.push(Trajectory::default());
        }
        self.last_mut().push(*position);
        self
    }

    fn last(&self) -> &Trajectory {
        self.trajectories.last().unwrap()
    }

    fn last_mut(&mut self) -> &mut Trajectory {
        self.trajectories.last_mut().unwrap()
    }

    fn add_lognorm(&self, profile: &mut UserProfile) {
        if let Some(lognorm) =
            LogNormalProfile::average(self.trajectories.iter().filter_map(|t| t.log_normal()))
        {
            profile.with_lognorm(lognorm);
        }
    }

    fn add_averages(&self, profile: &mut UserProfile) {
        if let Some((v, a)) =
            average_pair(self.trajectories.iter().filter_map(|t| t.average_speed()))
        {
            profile.with_average(v, a);
        }
    }
}

#[derive(Default)]
pub struct Trajectory {
    positions: Vec<TimedPosition>,
}

impl Trajectory {
    fn covers(&self, position: TimedPosition, rate: Duration) -> bool {
        self.positions.is_empty()
            || self
                .positions
                .last()
                .unwrap()
                .interval(position)
                .is_some_and(|interval| interval < rate * 3)
    }

    pub fn push(&mut self, position: TimedPosition) {
        self.positions.push(position);
    }

    fn average_speed(&self) -> Option<(f32, f32)> {
        let speeds = self.speeds();
        let accelerations = map_pairs(&speeds, |prev, next| prev.acceleration(*next));
        Some((
            average(speeds.iter().map(|s| s.speed))?,
            average(accelerations.into_iter())?,
        ))
    }

    fn log_normal(&self) -> Option<LogNormalProfile> {
        let mode = self
            .speeds()
            .iter()
            .max_by(|left, right| left.speed.total_cmp(&right.speed))
            .map(|s| s.timestamp)?
            - self.start()?;
        let median = self.end()? - self.start()?;
        LogNormalProfile::from_mode_median(mode.as_secs_f32(), median.as_secs_f32())
    }

    fn start(&self) -> Option<Duration> {
        self.positions.first().map(|t| t.timestamp)
    }

    fn end(&self) -> Option<Duration> {
        self.positions.last().map(|t| t.timestamp)
    }

    fn speeds(&self) -> Vec<TimedSpeed> {
        map_pairs(&self.positions, |prev, next| prev.speed(*next))
    }
}

#[derive(Clone, Copy)]
pub struct TimedPosition {
    timestamp: Duration,
    position: Vector,
}

impl TimedPosition {
    pub fn from_parts(timestamp: Duration, position: Vector) -> Self {
        Self {
            timestamp,
            position,
        }
    }

    pub fn new(token: &TimedToken) -> Option<Self> {
        if let &Token::MoveMouse(x, y, Coordinate::Abs) = token.enigo()? {
            Some(Self {
                timestamp: token.timestamp(),
                position: Vector::from_coords((x, y)),
            })
        } else {
            None
        }
    }

    fn interval(&self, other: Self) -> Option<Duration> {
        if other.timestamp < self.timestamp {
            None
        } else {
            Some(other.timestamp - self.timestamp)
        }
    }

    fn speed(&self, other: Self) -> TimedSpeed {
        TimedSpeed::new(
            self.timestamp,
            derivative(
                (self.position - other.position).len(),
                self.timestamp,
                other.timestamp,
            ),
        )
    }
}

#[derive(Clone, Copy)]
struct TimedSpeed {
    timestamp: Duration,
    speed: f32,
}

impl TimedSpeed {
    fn new(timestamp: Duration, speed: f32) -> Self {
        Self { timestamp, speed }
    }

    fn acceleration(&self, other: Self) -> f32 {
        derivative(
            (other.speed - self.speed).abs(),
            self.timestamp,
            other.timestamp,
        )
    }
}

fn derivative(diff: f32, begin: Duration, end: Duration) -> f32 {
    diff / (end - begin).as_secs_f32()
}

impl CalculateUserProfile for Trajectories {
    fn calculate(&self) -> anyhow::Result<UserProfile> {
        let mut profile = UserProfile::new();
        profile.with_polling_rate(self.rate);
        self.add_averages(&mut profile);
        self.add_lognorm(&mut profile);
        Ok(profile)
    }
}

fn map_pairs<T, U, F: FnMut(&T, &T) -> U>(slice: &[T], mut f: F) -> Vec<U> {
    slice
        .iter()
        .zip(slice.iter().skip(1))
        .map(|(prev, next)| f(prev, next))
        .collect()
}

fn average(iter: impl Iterator<Item = f32>) -> Option<f32> {
    let v = iter.collect::<Vec<_>>();
    (!v.is_empty()).then_some(())?;
    Some(v.iter().sum::<f32>() / v.len() as f32)
}

fn average_pair(iter: impl Iterator<Item = (f32, f32)>) -> Option<(f32, f32)> {
    let v = iter.collect::<Vec<_>>();
    Some((
        average(v.iter().map(|(x, _)| x).copied())?,
        average(v.iter().map(|(_, y)| y).copied())?,
    ))
}

#[cfg(test)]
mod test {
    use std::time::Duration;

    use super::{TimedPosition, Trajectories, Trajectory, polling_rate};
    use crate::monkey::model::{Coordinate, TimedToken, Token};

    #[test]
    fn measures_polling_rate() {
        assert_eq!(
            Some(Duration::from_millis(5)),
            polling_rate(&two_trajectories())
        );
    }

    #[test]
    fn detects_stop() {
        assert_eq!(2, found_trajectories().len());
    }

    #[test]
    fn trajectory_populated() {
        assert_eq!(4, found_trajectories()[1].positions.len());
    }

    fn found_trajectories() -> Vec<Trajectory> {
        Trajectories::from_positions(&two_trajectories()).trajectories
    }

    fn two_trajectories() -> Vec<TimedPosition> {
        vec![
            position(0, 1),
            position(4, 2),
            position(9, 3),
            position(209, 3),
            position(214, 4),
            position(218, 5),
            position(223, 6),
        ]
    }

    fn position(millis: u64, x: i32) -> TimedPosition {
        TimedPosition::new(&TimedToken::new(
            Duration::from_millis(millis),
            Token::MoveMouse(x, 0, Coordinate::Abs),
        ))
        .unwrap()
    }
}
