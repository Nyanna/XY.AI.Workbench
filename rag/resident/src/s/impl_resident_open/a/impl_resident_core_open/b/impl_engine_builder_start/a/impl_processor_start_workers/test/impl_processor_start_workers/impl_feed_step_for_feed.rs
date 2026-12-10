#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::feed::Feed;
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
