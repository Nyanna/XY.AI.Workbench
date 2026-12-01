use crate::b::item::Item;
use std::sync::atomic::Ordering::Acquire;

impl<M, P, R, E> Item<M, P, R, E> {
    pub(crate) fn state(&self) -> u8 {
        self.state.load(Acquire)
    }
}
