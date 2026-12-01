use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::b::arena_buf::ArenaBuf;
use crate::a::arena_kind::ArenaKind;
use crate::h::inner_cpu::InnerCpu;
use crate::a::mem_info::MemInfo;
use std::option::Option::Some;

impl InnerCpu {
    pub(crate) fn sums(&self) -> MemInfo {
        let mut free = 0u64;
        let mut total = 0u64;
        for (kind, buf) in &self.buffers {
            if let Some(a) = self.allocators.allocator(*kind) {
                free = free.saturating_add(a.available());
            }
            total = total.saturating_add(buf.capacity);
        }
        MemInfo { free, total }
    }
}
