use crate::c::claim_queue::ClaimQueue;
use std::option::Option;

impl<M, P, R, E> ClaimQueue<M, P, R, E> {
    pub(crate) fn take_payload(&mut self) -> Option<P> {
        self.payload.take()
    }
}
