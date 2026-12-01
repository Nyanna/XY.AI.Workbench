use crate::f::inner_staging::InnerStaging;
use std::sync::Condvar;
use std::sync::Mutex;

pub(crate) struct StagingRing {
    pub(crate) slot_size: usize,
    pub(crate) inner: Mutex<InnerStaging>,
    /// Signalled when a slot is released or starts a transfer.
    pub(crate) changed: Condvar,
}

#[cfg(test)]
#[path = "test/staging_ring.rs"]
mod tests;
