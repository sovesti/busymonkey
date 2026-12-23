//! Finding typed text in a recording (#76)

use crate::monkey::model::{Direction, Key, Token};
use crate::monkey::profile::typing::{CharClass, KeyRole};

/// Fewer non-space chars than this are replayed key by key
const MIN_TEXT_CHARS: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub enum Segment {
    Tokens(Vec<Token>),
    /// Text as it was left after typing, Backspace applied
    Text(String),
}

/// Splits a recording into typed text and everything else
///
/// Typing is a run of char keys, Space, Shift, Caps Lock and Backspace
/// while no other key is held: with Ctrl, Alt or Meta down, chars are
/// shortcuts and stay as they are.
pub fn split_typing(tokens: &[Token]) -> Vec<Segment> {
    let mut splitter = Splitter::default();
    for token in tokens {
        splitter.add(token);
    }
    splitter.finish()
}

#[derive(Default)]
struct Splitter {
    segments: Vec<Segment>,
    other: Vec<Token>,
    run: Run,
    /// Non-typing keys that are down now
    held: Vec<Key>,
}

#[derive(Default)]
struct Run {
    tokens: Vec<Token>,
    text: String,
    shift: bool,
    caps: bool,
}

impl Splitter {
    fn add(&mut self, token: &Token) {
        if self.held.is_empty()
            && let Token::Key(key, dir) = token
            && self.run.accept(key, *dir)
        {
            self.run.tokens.push(token.clone());
            return;
        }
        self.flush_run();
        if let Token::Key(key, dir) = token {
            match dir {
                Direction::Press => self.held.push(*key),
                Direction::Release => self.held.retain(|k| k != key),
                Direction::Click => {}
            }
        }
        self.other.push(token.clone());
    }

    fn flush_run(&mut self) {
        let run = std::mem::take(&mut self.run);
        let chars = run.text.chars().filter(|c| !c.is_whitespace()).count();
        if chars >= MIN_TEXT_CHARS {
            if !self.other.is_empty() {
                self.segments
                    .push(Segment::Tokens(std::mem::take(&mut self.other)));
            }
            self.segments.push(Segment::Text(run.text));
        } else {
            self.other.extend(run.tokens);
        }
    }

    fn finish(mut self) -> Vec<Segment> {
        self.flush_run();
        if !self.other.is_empty() {
            self.segments.push(Segment::Tokens(self.other));
        }
        self.segments
    }
}

impl Run {
    /// Applies a typing key to the text, `false` if it is not one
    fn accept(&mut self, key: &Key, dir: Direction) -> bool {
        let down = dir != Direction::Release;
        match (KeyRole::of(key), key) {
            (KeyRole::Char(class), _) => {
                if down {
                    self.text.push(self.char_of(key, class));
                }
            }
            (KeyRole::Modifier, Key::CapsLock) => self.caps ^= down,
            (KeyRole::Modifier, _) => self.shift = down,
            (KeyRole::Break, Key::Backspace) => {
                if down {
                    self.text.pop();
                }
            }
            (KeyRole::Break, _) => return false,
        }
        true
    }

    fn char_of(&self, key: &Key, class: CharClass) -> char {
        match (key, class) {
            (Key::Unicode(ch), _) if self.shift != self.caps => {
                ch.to_uppercase().next().unwrap_or(*ch)
            }
            (Key::Unicode(ch), _) => *ch,
            _ => ' ',
        }
    }
}

#[cfg(test)]
mod test {
    use super::{Segment, split_typing};
    use crate::monkey::model::{Button, Direction, Key, Token};

    fn typed(text: &str) -> Vec<Token> {
        text.chars()
            .flat_map(|ch| {
                let key = match ch {
                    ' ' => Key::Space,
                    '<' => Key::Backspace,
                    ch => Key::Unicode(ch),
                };
                [
                    Token::Key(key, Direction::Press),
                    Token::Key(key, Direction::Release),
                ]
            })
            .collect()
    }

    #[test]
    fn finds_text_between_clicks() {
        let click = Token::Button(Button::Left, Direction::Click);
        let mut tokens = vec![click.clone()];
        tokens.extend(typed("helo<lo wrold<<<<orld"));
        tokens.push(click.clone());
        assert_eq!(
            vec![
                Segment::Tokens(vec![click.clone()]),
                Segment::Text("hello world".into()),
                Segment::Tokens(vec![click]),
            ],
            split_typing(&tokens)
        );
    }

    #[test]
    fn shift_makes_capitals() {
        let mut tokens = vec![Token::Key(Key::LShift, Direction::Press)];
        tokens.extend(typed("r"));
        tokens.push(Token::Key(Key::LShift, Direction::Release));
        tokens.extend(typed("ust"));
        assert_eq!(vec![Segment::Text("Rust".into())], split_typing(&tokens));
    }

    #[test]
    fn shortcuts_are_not_text() {
        let mut tokens = vec![Token::Key(Key::LControl, Direction::Press)];
        tokens.extend(typed("cvs"));
        tokens.push(Token::Key(Key::LControl, Direction::Release));
        assert_eq!(vec![Segment::Tokens(tokens.clone())], split_typing(&tokens));
    }

    #[test]
    fn short_runs_stay_tokens() {
        let tokens = typed("ok");
        assert_eq!(vec![Segment::Tokens(tokens.clone())], split_typing(&tokens));
    }
}
