use crate::g::address_map::AddressMap;
use crate::a::epoch::Epoch;

impl AddressMap {
    pub(crate) fn epoch(&self) -> Epoch {
        self.epoch
    }
}
