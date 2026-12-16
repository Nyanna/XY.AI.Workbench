use crate::b::map_error::MapError::EpochOverflow;
use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl AddressMap {
    /// Clone with epoch + 1 and the same segments.
    pub(crate) fn successor(&self) -> Result<AddressMap, MapError> {
        let epoch = self.epoch.checked_add(1).ok_or(EpochOverflow)?;
        Ok(AddressMap {
            epoch,
            segments: Arc::clone(&self.segments),
        })
    }
}
