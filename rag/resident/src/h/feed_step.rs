use crate::g::iteration_outcome::IterationOutcome;
use std::marker::Send;
use std::time::Instant;
/// One feed pass of a sub-engine.
pub(crate) trait FeedStep: Send {
    fn feed(&mut self, now: Instant) -> IterationOutcome;
}
