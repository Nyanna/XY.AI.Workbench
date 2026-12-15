use crate::a::host_root_slot::HostRootSlot;
use crate::a::root_slot::RootSlot;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Release;

impl RootSlot for HostRootSlot {
    fn load_acquire(&self) -> u64 {
        self.value.load(Acquire)
    }

    fn store_release(&self, value: u64) {
        self.value.store(value, Release);
    }
}
