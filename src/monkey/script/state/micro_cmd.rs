use tokio::time::Instant;

use crate::monkey::script::{
    command::MicroCommand,
    state::{idle, once::Once, smooth_move},
    user::{
        ClickToken, CursorToken, KeyboardToken, PreToken, ScrollToken, UserState, UserTokenProto,
    },
    util::vector::Vector,
};

pub struct MicroCmd {
    inner: Box<dyn UserTokenProto>,
}

impl MicroCmd {
    pub fn new(cmd: MicroCommand, state: &UserState) -> Self {
        Self {
            inner: match cmd {
                MicroCommand::MoveToPosition(x, y) => Box::new(smooth_move(state, x, y)),
                MicroCommand::SetPosition(x, y) => Box::new(Once::new(
                    state,
                    PreToken::Cursor(CursorToken::SetPosition(Vector::from_coords((x, y)))),
                )),
                MicroCommand::ClickSelector(selector) => {
                    Box::new(Once::new(state, PreToken::BrowserClick(selector)))
                }
                MicroCommand::MouseButton(btn, dir) => {
                    Box::new(Once::new(state, PreToken::Click(ClickToken { btn, dir })))
                }
                MicroCommand::Key(key, dir) => Box::new(Once::new(
                    state,
                    PreToken::Keyboard(KeyboardToken { key, dir }),
                )),
                MicroCommand::Idle(duration) => Box::new(idle(state, duration)),
                MicroCommand::Scroll(val, axis) => Box::new(Once::new(
                    state,
                    PreToken::Scroll(ScrollToken { val, axis }),
                )),
            },
        }
    }
}

impl UserTokenProto for MicroCmd {
    fn poll_action(&mut self, state: &mut UserState) -> PreToken {
        self.inner.poll_action(state)
    }

    fn poll_timeout(&mut self, state: &UserState) -> Option<Instant> {
        self.inner.poll_timeout(state)
    }

    fn is_finished(&mut self, state: &UserState) -> bool {
        self.inner.is_finished(state)
    }
}
