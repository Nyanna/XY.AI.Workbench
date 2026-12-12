use crate::q::resident::Resident;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use std::result::Result;

impl Resident {
    /// Writes index `index` to `<index_dir>/<index>.parquet`; blocking.
    pub(crate) fn save(&self, index: &str) -> Result<(), ResidentError> {
        self.core.save(index)
    }
}
