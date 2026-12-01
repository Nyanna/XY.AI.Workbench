use crate::t::resident_config::ResidentConfig;
use crate::t::resident_error::ResidentError;
use crate::u::resident::Resident;

impl Resident {
    pub fn open(config: ResidentConfig) -> Result<Resident, ResidentError> {
        Err(ResidentError::Config("not wired".to_string()))
    }
}
