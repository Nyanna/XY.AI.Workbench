#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::feed::Feed;
use crate::h::feed_step::FeedStep;
use crate::g::iteration_outcome::IterationOutcome;
use std::marker::Send;
use std::ops::FnMut;
use std::time::Instant;

impl<F: FnMut() -> IterationOutcome + Send> FeedStep for Feed<F> {
    fn feed(&mut self, _: Instant) -> IterationOutcome {
        (self.0)()
    }
}
