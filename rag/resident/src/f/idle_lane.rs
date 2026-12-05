use crate::e::lane::Lane;
use std::time::Instant;

/// A free lane and when it was last given back.
pub(crate) struct IdleLane {
    pub(crate) lane: Lane,
    pub(crate) last_used: Instant,
}
