use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::a::epoch::Epoch;
use std::sync::Arc;
use std::vec::Vec;

impl AddressMap {
    pub(crate) fn new(epoch: Epoch) -> AddressMap {
        AddressMap {
            epoch,
            segments: Arc::new(Vec::new()),
        }
    }
}
