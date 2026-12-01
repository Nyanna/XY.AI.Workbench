use crate::a::mapped_root::MappedRoot;
use std::sync::atomic::AtomicU64;

impl MappedRoot {
    pub(crate) fn cell(&self) -> &AtomicU64 {
        unsafe { &*self.host.as_ptr().cast::<AtomicU64>() }
    }
}
