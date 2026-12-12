use crate::h::feed_step::FeedStep;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use std::boxed::Box;
use std::default::Default;
use std::time::Instant;
use std::vec::Vec;

pub(crate) fn feed_until_progress(
    feeds: &mut [Box<dyn FeedStep>],
    now: Instant,
) -> IterationOutcome {
    let mut idle = Vec::new();
    for feed in feeds {
        let mut outcome = feed.feed(now);
        if outcome.progress() {
            return outcome;
        }
        idle.append(&mut outcome.idle);
    }
    IterationOutcome {
        idle,
        ..IterationOutcome::default()
    }
}
