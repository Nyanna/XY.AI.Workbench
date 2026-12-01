use crate::a::addr::Addr;
use crate::f::entry_address::EntryAddress;

impl EntryAddress {
    pub(crate) fn device_base(&self) -> Addr {
        self.device_base
    }
}
