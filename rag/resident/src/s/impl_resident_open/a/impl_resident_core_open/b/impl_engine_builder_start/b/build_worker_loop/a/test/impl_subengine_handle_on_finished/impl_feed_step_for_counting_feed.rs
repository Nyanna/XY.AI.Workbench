use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::counting_feed::CountingFeed;
use crate::h::feed_step::FeedStep;
use crate::g::iteration_outcome::IterationOutcome;
use std::default::Default;
use std::sync::atomic::Ordering;
use std::time::Instant;
use std::sync::atomic::Ordering::SeqCst;

impl FeedStep for CountingFeed {
    fn feed(&mut self, _now: Instant) -> IterationOutcome {
        let n = self.pulls.fetch_add(1, SeqCst) + 1;
        IterationOutcome {
            claimed: n,
            ..IterationOutcome::default()
        }
    }
}
