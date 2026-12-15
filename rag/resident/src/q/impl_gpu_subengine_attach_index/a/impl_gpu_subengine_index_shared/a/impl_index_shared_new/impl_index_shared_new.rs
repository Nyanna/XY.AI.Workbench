use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::f::gpu_error::GpuError;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::index_shared::IndexShared;
use crate::a::root_slot::RootSlot;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::c::table_sink::TableSink;
use crate::g::table_swap::TableSwap;
use std::clone::Clone;
use std::default::Default;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::b::allocator_error::AllocatorError::AllocationFailed;
use crate::e::gpu_manager_error::GpuManagerError::Arena;
use crate::f::gpu_error::GpuError::IndexMemory;
use crate::f::gpu_error::GpuError::Memory;

impl IndexShared {
    /// Both the arena and the table use the one `IndexSegments` allocator.
    pub(crate) fn new(
        allocators: Arc<AllocatorSet>,
        sink: Arc<dyn TableSink>,
        root: Arc<dyn RootSlot>,
    ) -> Result<IndexShared, GpuError> {
        let allocator = allocators
            .shared(IndexSegments)
            .ok_or(Memory(AllocationFailed))?;
        let arena = SegmentArena::new(Arc::clone(&allocator), SegmentArenaConfig::default())
            .map_err(|e| IndexMemory(Arena(e)))?;
        let swap = Arc::new(TableSwap::new(allocator, sink, root));
        Ok(IndexShared {
            arena,
            swap,
            allocators,
        })
    }
}
