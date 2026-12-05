use crate::t::resident_config::ResidentConfig;
pub struct Resident {
    pub(crate) config: ResidentConfig,
    pub(crate) core: ResidentCore,
}
#[cfg(test)]
#[path = "test/resident.rs"]
mod tests;
use crate::u::resident_core::ResidentCore;
