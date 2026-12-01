use crate::b::channels::Channels;
use crate::c::claim_queue::ClaimQueue;
use crate::b::item::Item;
use crate::a::notifier_queue::NotifierQueue;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result;
use std::sync::atomic::Ordering::Release;

impl<M, P, R, E> ClaimQueue<M, P, R, E> {
    pub(crate) fn finish(&mut self, state: u8, result: Option<Result<R, E>>) {
        if self.done {
            return;
        }
        self.done = true;
        if let Some(result) = result {
            unsafe { *self.item.result.get() = Some(result) };
        }
        self.item.state.store(state, Release);
        self.item.notifier.bump();
        self.channels.completed.bump();
    }
}
