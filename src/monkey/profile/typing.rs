//! Keystroke timing profile (#76).
//!
//! Inter-keystroke intervals (IKI, key-down to key-down) follow the
//! autoregressive mixture model M4 from Roeser et al., "Modelling typing
//! disfluencies as finite mixture process" (Reading and Writing, 2021):
//!
//! ```text
//! x_n = ln IKI_n
//! x_n ~ (1 - θ) · N(c + φ·x_{n-1},     σ²)    fluent typing
//!     +      θ  · N(c + φ·x_{n-1} + δ, σ'²)   disfluency, δ > 0, σ' ≥ σ
//! ```
//!
//! One model is kept for transitions within a word and one for transitions
//! next to a space. Task- and bigram-specific effects are ignored for now.
//! Parameters are fitted with EM: the M-step is a weighted least squares
//! for `(c, φ, δ)`, solved with `nalgebra`.

use std::time::Duration;

use nalgebra::{Matrix2, Matrix3, Vector2, Vector3};
use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::monkey::model::{Direction, Key, TimedToken, Token};

/// Intervals longer than this are a break in typing, not a slow keystroke.
/// They split the series and are not fitted.
pub const PAUSE_CUTOFF: Duration = Duration::from_secs(5);
/// Shortest interval the generator produces.
pub const MIN_INTERVAL: Duration = Duration::from_millis(15);
/// Fewer transitions than this keep the default model.
const MIN_SAMPLES: usize = 20;
const EM_ITERATIONS: usize = 500;
const EM_TOLERANCE: f64 = 1e-9;
const MIN_SIGMA: f64 = 0.02;
const MAX_PHI: f64 = 0.95;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharClass {
    /// Part of a word: letters, digits, punctuation
    Word,
    /// Word separator
    Space,
}

impl CharClass {
    pub fn of(ch: char) -> Self {
        if ch.is_whitespace() {
            Self::Space
        } else {
            Self::Word
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transition {
    WithinWord,
    BetweenWords,
}

impl Transition {
    pub fn new(from: CharClass, to: CharClass) -> Self {
        match (from, to) {
            (CharClass::Word, CharClass::Word) => Self::WithinWord,
            _ => Self::BetweenWords,
        }
    }
}

/// Autoregressive mixture model of log intervals, see module docs
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct IntervalModel {
    /// Intercept, log seconds
    pub c: f64,
    /// Autoregressive coefficient on the previous log interval
    pub phi: f64,
    /// Fluent component spread
    pub sigma: f64,
    /// Disfluent component spread
    pub sigma_dis: f64,
    /// Disfluency slowdown, log seconds
    pub delta: f64,
    /// Disfluency probability
    pub theta: f64,
    /// Longest observed interval, seconds
    pub max: f64,
}

impl IntervalModel {
    fn with_mean(mean: Duration, prev: Duration, max: Duration) -> Self {
        let phi = 0.2;
        Self {
            c: mean.as_secs_f64().ln() - phi * prev.as_secs_f64().ln(),
            phi,
            sigma: 0.3,
            sigma_dis: 0.6,
            delta: 0.9,
            theta: 0.15,
            max: max.as_secs_f64(),
        }
    }

    pub fn default_within() -> Self {
        Self::with_mean(
            Duration::from_millis(150),
            Duration::from_millis(150),
            Duration::from_millis(1500),
        )
    }

    pub fn default_between() -> Self {
        Self {
            theta: 0.25,
            sigma: 0.35,
            sigma_dis: 0.7,
            ..Self::with_mean(
                Duration::from_millis(250),
                Duration::from_millis(150),
                Duration::from_millis(3000),
            )
        }
    }

    /// Fluent mean of `ln IKI` when the previous interval is `prev`
    fn location(&self, prev: f64) -> f64 {
        self.c + self.phi * prev
    }

    /// Next interval after one of `prev` log seconds
    pub fn sample(&self, prev: f64, rng: &mut impl Rng) -> Duration {
        let (mean, sd) = if rng.random::<f64>() < self.theta {
            (self.location(prev) + self.delta, self.sigma_dis)
        } else {
            (self.location(prev), self.sigma)
        };
        let secs = (mean + sd * standard_normal(rng)).exp();
        Duration::from_secs_f64(secs.clamp(
            MIN_INTERVAL.as_secs_f64(),
            self.max.max(MIN_INTERVAL.as_secs_f64()),
        ))
    }

    /// Fits the model to `(previous, current)` log-interval pairs
    pub fn fit(pairs: &[(f64, f64)], max: f64) -> Option<Self> {
        if pairs.len() < MIN_SAMPLES {
            return None;
        }
        let (c, phi, residual) = ols(pairs)?;
        let mut model = Self {
            c,
            phi: phi.clamp(-MAX_PHI, MAX_PHI),
            sigma: residual.max(MIN_SIGMA),
            sigma_dis: (2.0 * residual).max(2.0 * MIN_SIGMA),
            delta: residual.max(MIN_SIGMA),
            theta: 0.2,
            max,
        };
        let mut last = f64::NEG_INFINITY;
        for _ in 0..EM_ITERATIONS {
            let (resp, log_lik) = model.expect(pairs);
            model.maximize(pairs, &resp)?;
            if (log_lik - last).abs() < EM_TOLERANCE {
                break;
            }
            last = log_lik;
        }
        Some(model)
    }

    /// E-step: probability of each pair being a disfluency, and log likelihood
    fn expect(&self, pairs: &[(f64, f64)]) -> (Vec<f64>, f64) {
        let mut log_lik = 0.0;
        let resp = pairs
            .iter()
            .map(|&(prev, x)| {
                let m = self.location(prev);
                let fluent = (1.0 - self.theta).ln() + log_normal_pdf(x, m, self.sigma);
                let dis = self.theta.ln() + log_normal_pdf(x, m + self.delta, self.sigma_dis);
                let total = log_sum_exp(fluent, dis);
                log_lik += total;
                (dis - total).exp()
            })
            .collect();
        (resp, log_lik)
    }

    /// M-step. `(c, φ, δ)` minimize
    /// `Σ (1-r)(x - c - φx')²/σ² + r(x - c - φx' - δ)²/σ'²`,
    /// then spreads and θ are the weighted moments.
    fn maximize(&mut self, pairs: &[(f64, f64)], resp: &[f64]) -> Option<()> {
        let mut a = Matrix3::<f64>::zeros();
        let mut b = Vector3::<f64>::zeros();
        let (wf, wd) = (self.sigma.powi(-2), self.sigma_dis.powi(-2));
        for (&(prev, x), &r) in pairs.iter().zip(resp) {
            for (row, w) in [
                (Vector3::new(1.0, prev, 0.0), (1.0 - r) * wf),
                (Vector3::new(1.0, prev, 1.0), r * wd),
            ] {
                a += w * row * row.transpose();
                b += w * x * row;
            }
        }
        let sol = a.lu().solve(&b)?;
        self.phi = sol[1].clamp(-MAX_PHI, MAX_PHI);
        self.c = sol[0];
        self.delta = sol[2].max(0.0);

        let (mut sf, mut sd, mut nf, mut nd) = (0.0, 0.0, 0.0, 0.0);
        for (&(prev, x), &r) in pairs.iter().zip(resp) {
            let e = x - self.location(prev);
            sf += (1.0 - r) * e * e;
            nf += 1.0 - r;
            sd += r * (e - self.delta).powi(2);
            nd += r;
        }
        let n = pairs.len() as f64;
        self.sigma = (sf / nf.max(f64::EPSILON)).sqrt().max(MIN_SIGMA);
        self.sigma_dis = (sd / nd.max(f64::EPSILON)).sqrt().max(self.sigma);
        self.theta = (nd / n).clamp(1e-3, 1.0 - 1e-3);
        Some(())
    }
}

/// Key hold time (key-down to key-up), `ln hold ~ N(mu, sigma²)`
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HoldModel {
    pub mu: f64,
    pub sigma: f64,
}

impl HoldModel {
    pub fn sample(&self, rng: &mut impl Rng) -> Duration {
        let secs = (self.mu + self.sigma * standard_normal(rng)).exp();
        Duration::from_secs_f64(secs.clamp(0.01, 0.5))
    }

    fn fit(logs: &[f64]) -> Option<Self> {
        if logs.len() < MIN_SAMPLES {
            return None;
        }
        let n = logs.len() as f64;
        let mu = logs.iter().sum::<f64>() / n;
        let var = logs.iter().map(|x| (x - mu).powi(2)).sum::<f64>() / n;
        Some(Self {
            mu,
            sigma: var.sqrt().max(MIN_SIGMA),
        })
    }
}

impl Default for HoldModel {
    fn default() -> Self {
        Self {
            mu: Duration::from_millis(90).as_secs_f64().ln(),
            sigma: 0.25,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TypingProfile {
    pub within: IntervalModel,
    pub between: IntervalModel,
    pub hold: HoldModel,
}

impl Default for TypingProfile {
    fn default() -> Self {
        Self {
            within: IntervalModel::default_within(),
            between: IntervalModel::default_between(),
            hold: HoldModel::default(),
        }
    }
}

impl TypingProfile {
    pub fn model(&self, transition: Transition) -> &IntervalModel {
        match transition {
            Transition::WithinWord => &self.within,
            Transition::BetweenWords => &self.between,
        }
    }

    /// `ln IKI` to start a text with: the fluent within-word stationary mean
    pub fn initial_log_interval(&self) -> f64 {
        self.within.c / (1.0 - self.within.phi)
    }
}

/// How a recorded key takes part in typing
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyRole {
    Char(CharClass),
    /// Shift, Caps Lock: neither a keystroke of its own nor a break
    Modifier,
    /// Anything else (Backspace, arrows, shortcuts, mouse buttons) breaks the series
    Break,
}

impl KeyRole {
    pub fn of(key: &Key) -> Self {
        match key {
            Key::Unicode(ch) => Self::Char(CharClass::of(*ch)),
            Key::Space => Self::Char(CharClass::Space),
            Key::Shift | Key::LShift | Key::RShift | Key::CapsLock => Self::Modifier,
            _ => Self::Break,
        }
    }
}

/// Key and button events seen while recording
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TypingSamples {
    events: Vec<TimedToken>,
}

impl TypingSamples {
    pub fn add(&mut self, token: &TimedToken) {
        if matches!(
            token.enigo(),
            Some(Token::Key(..)) | Some(Token::Button(..))
        ) {
            self.events.push(token.clone());
        }
    }

    pub fn clear(&mut self) {
        self.events.clear();
    }

    pub fn events(&self) -> &[TimedToken] {
        &self.events
    }

    pub fn intervals(&self) -> Intervals {
        Intervals::from_events(&self.events)
    }

    /// Fitted profile; models without enough data keep their defaults
    pub fn fit(&self) -> TypingProfile {
        let intervals = self.intervals();
        let default = TypingProfile::default();
        TypingProfile {
            within: intervals
                .fit(Transition::WithinWord)
                .unwrap_or(default.within),
            between: intervals
                .fit(Transition::BetweenWords)
                .unwrap_or(default.between),
            hold: HoldModel::fit(&intervals.holds).unwrap_or(default.hold),
        }
    }
}

/// One measured interval
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    pub transition: Transition,
    /// `ln IKI` of the previous interval in the same series
    pub prev: Option<f64>,
    pub log: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Intervals {
    pub intervals: Vec<Interval>,
    /// `ln` of key hold times, seconds
    pub holds: Vec<f64>,
}

impl Intervals {
    pub fn from_events(events: &[TimedToken]) -> Self {
        let mut result = Self::default();
        let mut last: Option<(Duration, CharClass)> = None;
        let mut prev: Option<f64> = None;
        let mut pressed: Vec<(Key, Duration)> = vec![];
        for event in events {
            let t = event.timestamp();
            let (key, dir) = match event.token().enigo() {
                Some(Token::Key(key, dir)) => (*key, *dir),
                _ => {
                    (last, prev) = (None, None);
                    continue;
                }
            };
            match (KeyRole::of(&key), dir) {
                (KeyRole::Modifier, _) => {}
                (KeyRole::Break, Direction::Release) => {}
                (KeyRole::Break, _) => (last, prev) = (None, None),
                (KeyRole::Char(_), Direction::Release) => {
                    if let Some(i) = pressed.iter().position(|(k, _)| *k == key) {
                        let (_, down) = pressed.swap_remove(i);
                        if let Some(hold) = t.checked_sub(down).filter(|h| !h.is_zero()) {
                            result.holds.push(hold.as_secs_f64().ln());
                        }
                    }
                }
                (KeyRole::Char(class), dir) => {
                    if let Some((t0, class0)) = last {
                        match t
                            .checked_sub(t0)
                            .filter(|d| !d.is_zero() && *d <= PAUSE_CUTOFF)
                        {
                            Some(iki) => {
                                let log = iki.as_secs_f64().ln();
                                result.intervals.push(Interval {
                                    transition: Transition::new(class0, class),
                                    prev,
                                    log,
                                });
                                prev = Some(log);
                            }
                            None => prev = None,
                        }
                    }
                    last = Some((t, class));
                    if dir == Direction::Press {
                        pressed.retain(|(k, _)| *k != key);
                        pressed.push((key, t));
                    }
                }
            }
        }
        result
    }

    pub fn of(&self, transition: Transition) -> impl Iterator<Item = &Interval> {
        self.intervals
            .iter()
            .filter(move |i| i.transition == transition)
    }

    pub fn fit(&self, transition: Transition) -> Option<IntervalModel> {
        let max = self.of(transition).map(|i| i.log).reduce(f64::max)?.exp();
        let pairs: Vec<_> = self
            .of(transition)
            .filter_map(|i| Some((i.prev?, i.log)))
            .collect();
        IntervalModel::fit(&pairs, max)
    }
}

/// Writes events as `<micros>\t<json token>` lines
#[cfg(not(feature = "web"))]
pub fn write_events_csv(events: &[TimedToken], path: &str) -> anyhow::Result<()> {
    use std::fmt::Write;

    let mut out = String::new();
    for event in events {
        let token = serde_json::to_string(event.token())?;
        writeln!(out, "{}\t{token}", event.timestamp().as_micros())?;
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, out)?;
    Ok(())
}

/// Reads what `write_events_csv` wrote
#[cfg(not(feature = "web"))]
pub fn read_events_csv(path: &str) -> anyhow::Result<Vec<TimedToken>> {
    use anyhow::Context;

    std::fs::read_to_string(path)?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (micros, token) = line.split_once('\t').context("no tab")?;
            Ok(TimedToken::new(
                Duration::from_micros(micros.parse()?),
                serde_json::from_str::<Token>(token)?,
            ))
        })
        .collect()
}

/// Ordinary least squares `x = c + φ·prev`: `(c, φ, residual sd)`
fn ols(pairs: &[(f64, f64)]) -> Option<(f64, f64, f64)> {
    let mut a = Matrix2::<f64>::zeros();
    let mut b = Vector2::<f64>::zeros();
    for &(prev, x) in pairs {
        let row = Vector2::new(1.0, prev);
        a += row * row.transpose();
        b += x * row;
    }
    let sol = a.lu().solve(&b)?;
    let (c, phi) = (sol[0], sol[1]);
    let var = pairs
        .iter()
        .map(|&(prev, x)| (x - c - phi * prev).powi(2))
        .sum::<f64>()
        / pairs.len() as f64;
    Some((c, phi, var.sqrt()))
}

fn standard_normal(rng: &mut impl Rng) -> f64 {
    // Box-Muller
    let u1 = 1.0 - rng.random::<f64>();
    let u2 = rng.random::<f64>();
    (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
}

fn log_normal_pdf(x: f64, mean: f64, sd: f64) -> f64 {
    let z = (x - mean) / sd;
    -0.5 * z * z - sd.ln() - 0.5 * (std::f64::consts::TAU).ln()
}

fn log_sum_exp(a: f64, b: f64) -> f64 {
    let m = a.max(b);
    m + ((a - m).exp() + (b - m).exp()).ln()
}

#[cfg(test)]
mod test {
    use std::time::Duration;

    use rand::SeedableRng;
    use rand::rngs::SmallRng;

    use super::*;

    fn simulate(model: &IntervalModel, n: usize, rng: &mut SmallRng) -> Vec<(f64, f64)> {
        let mut prev = model.c / (1.0 - model.phi);
        (0..n)
            .map(|_| {
                let x = model.sample(prev, rng).as_secs_f64().ln();
                let pair = (prev, x);
                prev = x;
                pair
            })
            .collect()
    }

    #[test]
    fn em_recovers_parameters() {
        let truth = IntervalModel {
            c: -1.4,
            phi: 0.25,
            sigma: 0.25,
            sigma_dis: 0.6,
            delta: 1.0,
            theta: 0.2,
            max: 100.0,
        };
        let mut rng = SmallRng::seed_from_u64(76);
        let pairs = simulate(&truth, 20_000, &mut rng);
        let fit = IntervalModel::fit(&pairs, 100.0).unwrap();
        assert!((fit.phi - truth.phi).abs() < 0.05, "{fit:?}");
        assert!((fit.c - truth.c).abs() < 0.15, "{fit:?}");
        assert!((fit.theta - truth.theta).abs() < 0.05, "{fit:?}");
        assert!((fit.delta - truth.delta).abs() < 0.15, "{fit:?}");
        assert!((fit.sigma - truth.sigma).abs() < 0.05, "{fit:?}");
        assert!((fit.sigma_dis - truth.sigma_dis).abs() < 0.1, "{fit:?}");
    }

    #[test]
    fn too_few_samples_keep_default() {
        assert_eq!(None, IntervalModel::fit(&[(0.0, 0.0); 3], 1.0));
    }

    #[test]
    fn samples_stay_in_bounds() {
        let model = IntervalModel {
            max: 0.4,
            ..IntervalModel::default_between()
        };
        let mut rng = SmallRng::seed_from_u64(1);
        for _ in 0..1000 {
            let iki = model.sample(model.c, &mut rng);
            assert!(
                iki >= MIN_INTERVAL && iki <= Duration::from_millis(400),
                "{iki:?}"
            );
        }
    }

    fn key(ms: u64, key: Key, dir: Direction) -> TimedToken {
        TimedToken::new(Duration::from_millis(ms), Token::Key(key, dir))
    }

    #[test]
    fn splits_intervals_by_transition() {
        use Direction::*;
        let events = [
            key(0, Key::Unicode('a'), Press),
            key(80, Key::Unicode('a'), Release),
            key(100, Key::Unicode('b'), Press),
            key(150, Key::LShift, Press),
            key(190, Key::Unicode('b'), Release),
            key(300, Key::Space, Press),
            key(400, Key::Space, Release),
            key(500, Key::Unicode('c'), Press),
            key(9000, Key::Unicode('d'), Press),
            key(9100, Key::Backspace, Press),
            key(9200, Key::Unicode('e'), Press),
        ];
        let intervals = Intervals::from_events(&events);
        let got: Vec<_> = intervals
            .intervals
            .iter()
            .map(|i| {
                (
                    i.transition,
                    (i.log.exp() * 1000.0).round() as u64,
                    i.prev.is_some(),
                )
            })
            .collect();
        assert_eq!(
            vec![
                (Transition::WithinWord, 100, false),
                (Transition::BetweenWords, 200, true),
                (Transition::BetweenWords, 200, true),
            ],
            got
        );
        assert_eq!(3, intervals.holds.len());
    }
}
