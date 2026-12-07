use crate::t::resident_engine_error::resident_engine_error;
use crate::t::resident_error::ResidentError;
use crate::u::resident_core::ResidentCore;
use std::iter::Iterator;
use std::option::Option;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result;
use std::result::Result::Err;
use std::result::Result::Ok;
impl ResidentCore {
    /// Stops the engine, then saves every index. Saving comes last because only a stopped engine
    /// guarantees that no index write is still in flight, so the saved files are final.
    pub(crate) fn shutdown(self) -> Result<(), ResidentError> {
        let mut first: Option<ResidentError> = self
            .engine
            .shutdown()
            .map(|_| ())
            .err()
            .map(resident_engine_error);
        self.plans.sweep();
        for store in &self.indexes {
            if let Err(e) = store.save() {
                first.get_or_insert(e);
            }
        }
        match first {
            None => Ok(()),
            Some(e) => Err(e),
        }
    }
}
#[cfg(test)]
#[path = "test/impl_resident_core_shutdown.rs"]
mod tests;
