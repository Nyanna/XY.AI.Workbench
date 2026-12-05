use crate::t::resident_error::ResidentError;
use crate::u::resident::Resident;
impl Resident {
    /// Writes index `index` to `<index_dir>/<index>.parquet`; blocking.
    pub fn save(&self, index: &str) -> Result<(), ResidentError> {
        self.core.save(index)
    }
}
