use crate::monkey::{
    Instant,
    script::user::{PreToken, UserState, UserTokenProto},
};

/// Builds the inner proto from the state it is first polled with
///
/// Useful where a proto is created before the state is at hand,
/// e.g. in `CommandIntoProto`.
pub struct Deferred<F, P> {
    make: Option<F>,
    inner: Option<P>,
}

impl<F: FnOnce(&UserState) -> P, P: UserTokenProto> Deferred<F, P> {
    pub fn new(make: F) -> Self {
        Self {
            make: Some(make),
            inner: None,
        }
    }

    fn inner(&mut self, state: &UserState) -> &mut P {
        if let Some(make) = self.make.take() {
            self.inner = Some(make(state));
        }
        self.inner.as_mut().expect("built above")
    }
}

impl<F: FnOnce(&UserState) -> P, P: UserTokenProto> UserTokenProto for Deferred<F, P> {
    fn poll_action(&mut self, state: &mut UserState) -> PreToken {
        let inner = self.inner(state);
        inner.poll_action(state)
    }

    fn poll_timeout(&mut self, state: &UserState) -> Option<Instant> {
        self.inner(state).poll_timeout(state)
    }

    fn is_finished(&mut self, state: &UserState) -> bool {
        self.inner(state).is_finished(state)
    }
}
