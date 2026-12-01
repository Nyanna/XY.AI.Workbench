use crate::b::item::Item;
use crate::a::notifier_queue::NotifierQueue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::c::ticket::Ticket;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::time::Duration;
use std::time::Instant;

impl<M, P, R, E> Ticket<M, P, R, E> {
    /// Block until the item is final or the timeout expires.
    pub(crate) fn wait(&self, timeout: Option<Duration>) -> StateQueue {
        let deadline = timeout.and_then(|t| Instant::now().checked_add(t));
        loop {
            let seen = self.item.notifier.epoch();
            let state = self.state();
            if state.is_final() {
                return state;
            }
            let remaining = match (timeout, deadline) {
                (Some(_), Some(d)) => {
                    let rem = d.saturating_duration_since(Instant::now());
                    if rem.is_zero() {
                        return state;
                    }
                    Some(rem)
                }
                _ => None,
            };
            self.item.notifier.wait_change(seen, remaining);
        }
    }
}
