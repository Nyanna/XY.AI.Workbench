use crate::g::allocator_set::AllocatorSet;
use crate::h::index_shared::IndexShared;
use std::sync::Arc;

impl IndexShared {
    pub(crate) fn allocators(&self) -> &Arc<AllocatorSet> {
        &self.allocators
    }
}
