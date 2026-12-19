use crate::b::resident_config::ResidentConfig;
use crate::p::file_settings::FileSettings;
use crate::p::resident_core::resident_core::ResidentCore;
use std::sync::atomic::AtomicU64;
pub struct Resident {
    pub(crate) config: ResidentConfig,
    pub(crate) core: ResidentCore,
    pub(crate) files: Option<FileSettings>,
    pub(crate) discarded_search_hits: AtomicU64,
}
#[cfg(test)]
#[path = "test/resident.rs"]
mod tests;
