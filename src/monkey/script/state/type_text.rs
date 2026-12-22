//! Typing a text with human keystroke timing (#76)
//!
//! Every key goes through the finite state machine from the keyboard
//! research (§2.4): `Released --KeyDown--> Pressed --KeyUp--> Released`.
//! Events are planned ahead and kept in a queue: the next key-down comes
//! one inter-keystroke interval after the previous key-down (sampled from
//! `TypingProfile`), a key-up comes one hold time after its key-down.
//! Holds may overlap the next key-down (rollover); a repeated key is
//! released before it is pressed again.

use std::time::Duration;

use enigo::{Direction, Key};
use rand::rngs::SmallRng;

use crate::monkey::Instant;
use crate::monkey::profile::typing::{CharClass, Transition, TypingProfile};
use crate::monkey::script::command::char_key;
use crate::monkey::script::state::deferred::Deferred;
use crate::monkey::script::state::poll_rate_yield::{PollRateYield, TimedIterator};
use crate::monkey::script::user::{KeyboardToken, PreToken, UserState, UserTokenProto};

pub fn type_text(text: String) -> impl UserTokenProto + 'static {
    Deferred::new(move |state: &UserState| PollRateYield::new(state, TypeText::new(state, &text)))
}

pub struct TypeText {
    chars: Vec<char>,
    /// Index of the next char to press
    next: usize,
    next_press: Instant,
    /// `ln` of the last interval, for the autoregressive term
    prev_log: f64,
    /// Planned key-ups; a key is `Pressed` while it is here
    releases: Vec<(Instant, Key)>,
    profile: TypingProfile,
    rng: SmallRng,
}

impl TypeText {
    pub fn new(state: &UserState, text: &str) -> Self {
        let profile = state.cfg().typing;
        Self {
            chars: text.chars().collect(),
            next: 0,
            next_press: state.now(),
            prev_log: profile.initial_log_interval(),
            releases: vec![],
            profile,
            rng: rand::make_rng(),
        }
    }

    fn due_release(&self, now: Instant) -> Option<usize> {
        self.releases
            .iter()
            .enumerate()
            .filter(|(_, (at, _))| *at <= now)
            .min_by_key(|(_, (at, _))| *at)
            .map(|(i, _)| i)
    }

    fn release(&mut self, i: usize) -> PreToken {
        let (_, key) = self.releases.swap_remove(i);
        token(key, Direction::Release)
    }

    fn press(&mut self) -> PreToken {
        let ch = self.chars[self.next];
        let key = char_key(ch);
        // δ(Pressed, KeyDown) is not a valid transition: release first
        if let Some(i) = self.releases.iter().position(|(_, k)| *k == key) {
            return self.release(i);
        }
        let at = self.next_press;
        self.releases
            .push((at + self.profile.hold.sample(&mut self.rng), key));
        self.next += 1;
        if let Some(&next) = self.chars.get(self.next) {
            let transition = Transition::new(CharClass::of(ch), CharClass::of(next));
            let iki = self
                .profile
                .model(transition)
                .sample(self.prev_log, &mut self.rng);
            self.prev_log = iki.as_secs_f64().ln();
            self.next_press = at + iki;
        }
        token(key, Direction::Press)
    }

    fn press_due(&self, now: Instant) -> bool {
        self.next < self.chars.len() && self.next_press <= now
    }
}

impl TimedIterator for TypeText {
    type Item = PreToken;

    fn next(&mut self, state: &mut UserState, _delta: Duration) -> Option<PreToken> {
        let now = state.now();
        let release = self
            .due_release(now)
            .filter(|&i| !self.press_due(now) || self.releases[i].0 <= self.next_press);
        Some(match release {
            Some(i) => self.release(i),
            None if self.press_due(now) => self.press(),
            None => PreToken::Skip,
        })
    }

    fn is_finished(&mut self, _state: &UserState) -> bool {
        self.next >= self.chars.len() && self.releases.is_empty()
    }
}

fn token(key: Key, dir: Direction) -> PreToken {
    PreToken::Keyboard(KeyboardToken { key, dir })
}

#[cfg(test)]
pub(crate) mod test {
    use std::time::Duration;

    use enigo::{Direction, Key};

    use super::TypeText;
    use crate::monkey::model::{TimedToken, Token};
    use crate::monkey::profile::typing::{
        Interval, Intervals, Transition, TypingProfile, TypingSamples, read_events_csv,
    };
    use crate::monkey::record::text::{Segment, split_typing};
    use crate::monkey::script::state::poll_rate_yield::TimedIterator;
    use crate::monkey::script::user::UserCfg;
    use crate::monkey::script::user::{
        FromInit, Init, KeyboardToken, PreToken, TokenSource, UserState,
    };

    /// Runs `TypeText` with a 1 ms clock, returns timed key events
    pub(crate) fn type_events(text: &str) -> Vec<(Duration, Key, Direction)> {
        type_events_with(text, TypingProfile::default())
    }

    fn type_events_with(text: &str, typing: TypingProfile) -> Vec<(Duration, Key, Direction)> {
        let init = Init {
            cfg: UserCfg {
                typing,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut state = UserState::from_init(&init);
        let start = state.now();
        let mut iter = TypeText::new(&state, text);
        let mut events = vec![];
        let mut fuel = 1_000_000;
        while !iter.is_finished(&state) && fuel > 0 {
            if let Some(PreToken::Keyboard(KeyboardToken { key, dir })) =
                iter.next(&mut state, Duration::from_millis(1))
            {
                events.push((state.now() - start, key, dir));
            }
            state.handle_timeout(state.now() + Duration::from_millis(1));
            fuel -= 1;
        }
        assert!(fuel > 0, "TypeText did not finish");
        events
    }

    #[test]
    fn types_every_char_in_order() {
        let text = "hello wworld, Rust";
        let events = type_events(text);
        let pressed: String = events
            .iter()
            .filter(|(_, _, dir)| *dir == Direction::Press)
            .map(|(_, key, _)| match key {
                Key::Unicode(ch) => *ch,
                Key::Space => ' ',
                other => panic!("unexpected {other:?}"),
            })
            .collect();
        assert_eq!(text, pressed);
    }

    #[test]
    fn keys_follow_state_machine() {
        let events = type_events("aaa bbb ccc aaa");
        let mut down: Vec<Key> = vec![];
        for (_, key, dir) in &events {
            match dir {
                Direction::Press => {
                    assert!(!down.contains(key), "{key:?} pressed twice");
                    down.push(*key);
                }
                Direction::Release => {
                    let i = down
                        .iter()
                        .position(|k| k == key)
                        .expect("released unpressed key");
                    down.swap_remove(i);
                }
                Direction::Click => panic!("no clicks expected"),
            }
        }
        assert!(down.is_empty(), "{down:?} left pressed");
    }

    #[test]
    fn intervals_look_like_typing() {
        let text = "the quick brown fox jumps over the lazy dog ".repeat(20);
        let presses: Vec<_> = type_events(&text)
            .into_iter()
            .filter(|(_, _, dir)| *dir == Direction::Press)
            .map(|(t, _, _)| t)
            .collect();
        let total = *presses.last().unwrap() - presses[0];
        let mean = total / (presses.len() as u32 - 1);
        // default profile: ~150 ms within words, ~250 ms between, plus disfluencies
        assert!(
            mean > Duration::from_millis(100) && mean < Duration::from_millis(400),
            "{mean:?}"
        );
    }

    /// Real vs generated intervals for `tools/typing_plots`.
    ///
    /// Reads a recording dumped with `BUSYMONKEY_TYPING_DUMP`, fits the
    /// profile, types the same text with it and writes both interval series
    /// to `target/typing-plots/`.
    #[test]
    #[ignore = "needs a recording, see tools/typing_plots/README.md"]
    fn export_typing_intervals() {
        let input = std::env::var("BUSYMONKEY_TYPING_DUMP")
            .unwrap_or_else(|_| "target/typing-plots/real.tsv".to_owned());
        let real = read_events_csv(&input).expect("read recording");
        let mut samples = TypingSamples::default();
        real.iter().for_each(|event| samples.add(event));
        let profile = samples.fit();

        let tokens: Vec<Token> = real.iter().map(|event| event.token().clone()).collect();
        let text = split_typing(&tokens)
            .into_iter()
            .filter_map(|segment| match segment {
                Segment::Text(text) => Some(text),
                Segment::Tokens(_) => None,
            })
            .collect::<Vec<_>>()
            .join(" ");
        assert!(!text.is_empty(), "no typed text in {input}");

        let generated: Vec<TimedToken> = type_events_with(&text, profile)
            .into_iter()
            .map(|(t, key, dir)| TimedToken::new(t, Token::Key(key, dir)))
            .collect();

        let mut csv = String::from("source,transition,iki_ms,prev_ms\n");
        for (source, intervals) in [
            ("real", samples.intervals()),
            ("generated", Intervals::from_events(&generated)),
        ] {
            for Interval {
                transition,
                prev,
                log,
            } in intervals.intervals
            {
                let transition = match transition {
                    Transition::WithinWord => "within",
                    Transition::BetweenWords => "between",
                };
                let prev = prev.map_or(String::new(), |p| format!("{:.3}", p.exp() * 1000.0));
                csv += &format!("{source},{transition},{:.3},{prev}\n", log.exp() * 1000.0);
            }
        }
        std::fs::create_dir_all("target/typing-plots").unwrap();
        std::fs::write("target/typing-plots/intervals.csv", csv).unwrap();
        std::fs::write(
            "target/typing-plots/profile.json",
            serde_json::to_string_pretty(&profile).unwrap(),
        )
        .unwrap();
        println!("text: {text:?}\nprofile: {profile:#?}");
    }
}
