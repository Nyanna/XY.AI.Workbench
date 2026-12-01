use crate::t::resident_error::ResidentError;
use crate::u::resident::Resident;

impl Resident {
    pub fn save(&self, index: &str) -> Result<(), ResidentError> {
        Err(ResidentError::Config("not wired".to_string()))
    }
}
