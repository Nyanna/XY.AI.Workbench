use crate::d::completion_notifier::CompletionNotifier;
use crate::b::inner_completion::InnerCompletion;
use crate::c::shared_completion::SharedCompletion;
use crate::a::slot_completion::SlotCompletion;
use std::iter::Iterator;
use std::task::Waker;
use std::vec::Vec;

impl CompletionNotifier {
    /// Wakes all current waiters and marks all registered subscriptions as notified.
    pub(crate) fn notify_all(&self) {
        let wakers: Vec<Waker> = {
            let mut inner = self.shared.lock();
            inner
                .slots
                .values_mut()
                .filter_map(|slot| {
                    slot.notified = true;
                    slot.waker.take()
                })
                .collect()
        };
        for waker in wakers {
            waker.wake();
        }
    }
}
