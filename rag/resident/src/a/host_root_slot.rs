use std::sync::atomic::AtomicU64;

pub(crate) struct HostRootSlot {
    pub(crate) value: AtomicU64,
}
