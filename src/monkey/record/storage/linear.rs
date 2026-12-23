use std::time::Duration;

use dioxus::logger::tracing;
use dioxus::prelude::*;

use crate::monkey::model::{Button, Direction, RecordedToken, TimedToken, Token};
use crate::monkey::record::storage::RecordingStorage;

const CLICK_WINDOW: Duration = Duration::from_millis(150);
const CLICK_TOLERANCE_PX: u32 = 5;

#[derive(Clone, Default, Store)]
pub struct Linear {
    all: Vec<TimedToken>,
}

impl Linear {
    pub fn new() -> Self {
        Self::default()
    }

    fn merge_click(&mut self, next: &TimedToken) -> Option<()> {
        let release = Token::Button(Button::Left, Direction::Release);
        let browser_last = matches!(next.token(), RecordedToken::BrowserClick { .. });
        if !browser_last && next.enigo() != Some(&release) {
            return None;
        }

        let (index, previous) = self
            .all
            .iter()
            .enumerate()
            .rev()
            .take(64)
            .filter(|(_, t)| t.timestamp().abs_diff(next.timestamp()) <= CLICK_WINDOW)
            .filter(|(_, t)| {
                if browser_last {
                    t.enigo() == Some(&release)
                } else {
                    t.click_position.is_some()
                }
            })
            .min_by_key(|(_, t)| t.timestamp().abs_diff(next.timestamp()))?;

        let (click, up) = if browser_last {
            (next, index)
        } else {
            (previous, self.all.len())
        };
        let down = self.all[..up]
            .iter()
            .rposition(|t| matches!(t.enigo(), Some(Token::Button(Button::Left, _))))?;
        if self.all[down].enigo() != Some(&Token::Button(Button::Left, Direction::Press)) {
            return None;
        }
        let movement = self.all[down.saturating_sub(1)..up]
            .iter()
            .rev()
            .find(|t| t.is_abs_move());
        if let Some((x, y)) = click.click_position
            && let Some(Token::MoveMouse(mx, my, _)) = movement.and_then(TimedToken::enigo)
            && x.abs_diff(*mx).max(y.abs_diff(*my)) > CLICK_TOLERANCE_PX
        {
            return None;
        }

        let click = TimedToken::new(click.timestamp(), click.token().clone());
        self.all.remove(index);
        let down = down - usize::from(index < down);
        let mut start = down;
        if start > 0 && self.all[start - 1].is_abs_move() {
            start -= 1;
        }
        let mut end = down + 1;
        while end < up.min(self.all.len()) && self.all[end].is_abs_move() {
            end += 1;
        }
        self.all.splice(start..end, [click]);
        Some(())
    }

    #[cfg(test)]
    pub fn all(&self) -> &[TimedToken] {
        &self.all
    }
}

impl RecordingStorage for Linear {
    fn reset(&mut self) {
        self.all.clear();
    }

    fn add(&mut self, token: anyhow::Result<TimedToken>) {
        match token {
            Ok(next) => {
                if self.merge_click(&next).is_none() {
                    self.all.push(next);
                }
            }
            Err(err) => tracing::error!("error while recording tokens: {err:?}"),
        }
    }

    fn active(&self) -> bool {
        true
    }
}
