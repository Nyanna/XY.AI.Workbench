use crate::g::address_map::AddressMap;
use crate::a::epoch::Epoch;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use crate::b::map_error::MapError::StaleMapping;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl MappingStore {
    /// Snapshot only when `base` equals the published epoch.
    pub(crate) fn snapshot(&self, base: Epoch) -> Result<AddressMap, MapError> {
        let guard = self.read();
        if guard.epoch() == base {
            Ok(guard.clone())
        } else {
            Err(StaleMapping {
                base,
                published: guard.epoch(),
            })
        }
    }
}
