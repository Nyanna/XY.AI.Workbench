use crate::t::resident_error::ResidentError;
use crate::u::resident_core::ResidentCore;
use std::result::Result;

impl ResidentCore {
    /// Writes index `index` to its file; blocking.
    pub(crate) fn save(&self, index: &str) -> Result<(), ResidentError> {
        self.store(index)?.save().map(|_| ())
    }
}
