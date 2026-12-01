use crate::f::allocator::Allocator;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::allocators::allocators;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn config_validationSegment() {
    let (a, _) = allocators(65536);
    let bad = [
        SegmentArenaConfig {
            alignment: 100,
            ..Default::default()
        },
        SegmentArenaConfig {
            alignment: 128,
            ..Default::default()
        },
        SegmentArenaConfig {
            reserve_bp: 10_001,
            ..Default::default()
        },
        SegmentArenaConfig {
            concurrent_replacements: 0,
            ..Default::default()
        },
    ];
    for c in bad {
        assert_eq!(
            SegmentArena::new(Arc::clone(& a), c).err(),
            Some(SegmentArenaError::InvalidConfig)
        );
    }
    assert!(SegmentArena::new(a, SegmentArenaConfig::default()).is_ok());
}
