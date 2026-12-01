use crate::a::pin_count::PinCount;
use crate::c::track_spec::TrackSpec;
use std::time::Instant;

pub(crate) struct Tracked {
    pub(crate) spec: TrackSpec,
    pub(crate) hits: u64,
    pub(crate) last_used: Instant,
    pub(crate) priority: f64,
    pub(crate) pins: PinCount,
}
