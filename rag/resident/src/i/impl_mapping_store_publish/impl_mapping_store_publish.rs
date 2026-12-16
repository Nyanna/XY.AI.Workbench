use crate::b::map_error::MapError::StaleMapping;
use crate::g::address_map::AddressMap;
use crate::a::epoch::Epoch;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use std::cmp::PartialEq;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl MappingStore {
    /// Publishes only when `map.epoch() == published + 1`; returns the new epoch.
    pub(crate) fn publish(&self, map: AddressMap) -> Result<Epoch, MapError> {
        let mut guard = self.write();
        let published = guard.epoch();
        if published.checked_add(1) == Some(map.epoch()) {
            let epoch = map.epoch();
            *guard = map;
            Ok(epoch)
        } else {
            Err(StaleMapping {
                base: map.epoch().saturating_sub(1),
                published,
            })
        }
    }
}
