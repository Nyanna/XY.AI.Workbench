use crate::a::host_root_slot::HostRootSlot;
use crate::a::root_sentinel::ROOT_SENTINEL;
use std::sync::atomic::AtomicU64;

impl HostRootSlot {
    pub(crate) fn new() -> HostRootSlot {
        HostRootSlot {
            value: AtomicU64::new(ROOT_SENTINEL),
        }
    }
}
