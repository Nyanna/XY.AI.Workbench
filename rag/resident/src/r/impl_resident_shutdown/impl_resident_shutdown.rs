use crate::q::resident::Resident;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use std::result::Result;

impl Resident {
    /// Stops the engine, then saves every open index. Dropping a `Resident` stops the engine
    /// without saving.
    pub fn shutdown(self) -> Result<(), ResidentError> {
        self.core.shutdown()
    }
}
