use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::b::arena_buf::ArenaBuf;
use crate::a::arena_kind::ArenaKind;
use crate::i::cpu_backend::CpuBackend;
use crate::h::inner_cpu::InnerCpu;
use std::iter::Iterator;

impl CpuBackend {
    /// Collects completed deferred frees in all arenas; returns how many regions were released.
    pub(crate) fn reap(&self) -> usize {
        self.inner
            .buffers
            .keys()
            .filter_map(|kind| self.inner.allocators.allocator(*kind))
            .map(|a| a.reap())
            .sum()
    }
}
