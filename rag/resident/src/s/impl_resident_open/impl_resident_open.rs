use crate::q::resident::Resident;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::AtomicU64;
impl Resident {
    /// Opens every listed and every stored index and starts the engine on the selected devices.
    pub fn open(config: ResidentConfig) -> Result<Resident, ResidentError> {
        let core = ResidentCore::open(&config)?;
        Ok(Resident {
            config,
            core,
            files: None,
            discarded_search_hits: AtomicU64::new(0),
        })
    }
}
#[cfg(test)]
#[path = "test/impl_resident_open.rs"]
mod tests;
