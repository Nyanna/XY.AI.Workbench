use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::g::segment_arena::SegmentArena;
use crate::g::table_swap::TableSwap;
use std::sync::Arc;

/// Structures shared by all indexes of one sub-engine: the segment arena and the one table.
pub(crate) struct IndexShared {
    pub(crate) arena: SegmentArena<Arc<Allocator>>,
    pub(crate) swap: Arc<TableSwap>,
    pub(crate) allocators: Arc<AllocatorSet>,
}
