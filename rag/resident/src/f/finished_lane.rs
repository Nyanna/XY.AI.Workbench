use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::e::lane::Lane;
use crate::a::taken_via::TakenVia;
use std::result::Result;

/// A lane that finished.
pub(crate) struct FinishedLane {
    pub(crate) lane: Lane,
    pub(crate) event: Event,
    /// Caller tag given to `submit`.
    pub(crate) tag: u64,
    /// `Ok(())`: work completed. `Err`: the event query reported a failure.
    pub(crate) result: Result<(), EventError>,
    /// Which path handed the lane over.
    pub(crate) via: TakenVia,
}
