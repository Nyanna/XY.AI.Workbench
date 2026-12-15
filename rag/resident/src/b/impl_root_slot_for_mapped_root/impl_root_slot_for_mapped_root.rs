use crate::a::mapped_root::MappedRoot;
use crate::a::root_slot::RootSlot;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Release;

impl RootSlot for MappedRoot {
    fn load_acquire(&self) -> u64 {
        self.cell().load(Acquire)
    }

    fn store_release(&self, value: u64) {
        self.cell().store(value, Release);
    }
}
