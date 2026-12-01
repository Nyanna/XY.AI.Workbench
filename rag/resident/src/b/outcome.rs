use crate::a::discard_reason::DiscardReason;
use crate::a::skip_reason::SkipReason;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Outcome {
    Dominated,
    Discarded(DiscardReason),
    Skipped(SkipReason),
    Measured {
        time: Duration,
        deviation: f64,
        stable: bool,
        samples: usize,
        uncertainty: f64,
    },
}
