use crate::g::allocator_set::AllocatorSet;
use crate::h::reserved_vram::ReservedVram;
use std::sync::Arc;

impl ReservedVram {
    pub(crate) fn allocators(&self) -> &Arc<AllocatorSet> {
        &self.allocators
    }
}
