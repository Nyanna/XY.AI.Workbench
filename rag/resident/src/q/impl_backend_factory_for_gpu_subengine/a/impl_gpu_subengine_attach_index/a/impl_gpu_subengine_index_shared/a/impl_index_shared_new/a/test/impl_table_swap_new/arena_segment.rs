use crate::f::allocator::Allocator;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::allocators::allocators;
use std::sync::Arc;

pub(crate) fn arenaSegment(capacity: u64, config: SegmentArenaConfig) -> SegmentArena<Arc<Allocator>> {
    SegmentArena::new(allocators(capacity).0, config).unwrap()
}
