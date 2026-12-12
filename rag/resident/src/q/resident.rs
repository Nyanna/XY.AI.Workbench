use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use std::sync::atomic::AtomicU64;

pub(crate) struct Resident {
    pub(crate) config: ResidentConfig,
    pub(crate) core: ResidentCore,
    pub(crate) discarded_search_hits: AtomicU64,
}

#[cfg(test)]
#[path = "test/resident.rs"]
mod tests;
