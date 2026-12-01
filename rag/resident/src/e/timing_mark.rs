use crate::d::event::Event;
use std::clone::Clone;

/// A point in time on the stream of a lane.
#[derive(Debug, Clone)]
pub(crate) struct TimingMark {
    pub(crate) event: Event,
    pub(crate) id: u64,
}
