use crate::t::resident_config::ResidentConfig;
pub struct Resident {
    pub(crate) config: ResidentConfig,
    pub(crate) core: ResidentCore,
    pub(crate) discarded_search_hits: AtomicU64,
}
#[cfg(test)]
#[path = "test/resident.rs"]
mod tests;
use crate::u::resident_core::ResidentCore;
use std::sync::atomic::AtomicU64;
