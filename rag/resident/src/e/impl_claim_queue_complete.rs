use crate::c::claim_queue::ClaimQueue;
use crate::a::failed::FAILED;
use crate::a::succeeded::SUCCEEDED;
use std::option::Option::Some;
use std::result::Result;

impl<M, P, R, E> ClaimQueue<M, P, R, E> {
    /// Store the result and publish the final state.
    pub(crate) fn complete(mut self, result: Result<R, E>) {
        let state = if result.is_ok() { SUCCEEDED } else { FAILED };
        self.finish(state, Some(result));
    }
}
