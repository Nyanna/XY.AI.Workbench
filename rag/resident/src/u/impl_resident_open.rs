use crate::t::resident_config::ResidentConfig;
use crate::t::resident_error::ResidentError;
use crate::u::resident::Resident;
use crate::u::resident_core::ResidentCore;
use std::sync::atomic::AtomicU64;
impl Resident {
    /// Opens every listed and every stored index and starts the engine on the selected devices.
    pub fn open(config: ResidentConfig) -> Result<Resident, ResidentError> {
        let core = ResidentCore::open(&config)?;
        Ok(Resident {
            config,
            core,
            discarded_search_hits: AtomicU64::new(0),
        })
    }
}
