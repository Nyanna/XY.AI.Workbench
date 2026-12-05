use crate::t::resident_error::ResidentError;
use crate::u::resident::Resident;
impl Resident {
    /// Stops the engine, then saves every open index. Dropping a `Resident` stops the engine
    /// without saving.
    pub fn shutdown(self) -> Result<(), ResidentError> {
        self.core.shutdown()
    }
}
