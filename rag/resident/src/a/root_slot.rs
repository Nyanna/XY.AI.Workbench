use std::marker::Send;
use std::marker::Sync;

/// Storage of the root value. Only the host writes; the device reads with acquire.
pub(crate) trait RootSlot: Send + Sync {
    fn store_release(&self, value: u64);
    fn load_acquire(&self) -> u64;
}
