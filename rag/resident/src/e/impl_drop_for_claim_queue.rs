use crate::a::abandoned::ABANDONED;
use crate::c::claim_queue::ClaimQueue;
use std::ops::Drop;
use std::option::Option::None;

impl<M, P, R, E> Drop for ClaimQueue<M, P, R, E> {
    fn drop(&mut self) {
        self.finish(ABANDONED, None);
    }
}
