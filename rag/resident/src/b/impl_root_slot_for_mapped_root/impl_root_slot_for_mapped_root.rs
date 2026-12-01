use crate::a::mapped_root::MappedRoot;
use crate::a::root_slot::RootSlot;
use std::sync::atomic::Ordering;

impl RootSlot for MappedRoot {
    fn load_acquire(&self) -> u64 {
        self.cell().load(Ordering::Acquire)
    }

    fn store_release(&self, value: u64) {
        self.cell().store(value, Ordering::Release);
    }
}
