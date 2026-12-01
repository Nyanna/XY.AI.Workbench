use crate::f::allocator::Allocator;
use crate::a::batch_id::BatchId;
use crate::m::execute_embedding_batch::a::batch_input::BatchInput;
use crate::g::batch_interface::BatchInterface;
use crate::m::execute_embedding_batch::a::batch_success::BatchSuccess;
use crate::m::execute_embedding_batch::a::exec_config::ExecConfig;
use crate::e::exec_error::ExecError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::fixed_embedding::FixedEmbedding;
use crate::a::launch_outcome::LaunchOutcome;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::script_embedding::ScriptEmbedding;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::arena_embedding::arenaEmbedding;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::assert_ended::assert_ended;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::begun::begun;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::config::config;
use crate::m::execute_embedding_batch::execute_embedding_batch::execute_embedding_batch;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::fixed_embedding_fn::fixedEmbedding;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::input_region::input_region;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::partial::partial;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::scripted_embedding::scriptedEmbedding;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn arena_failure_releases_earlier_segments() {
    let arena = arenaEmbedding(4096);
    let script = scriptedEmbedding(vec![partial(), partial(), partial(), partial(), partial()]);
    let (batch, id) = begun(&script);
    let err = execute_embedding_batch(
        &batch,
        &arena,
        &fixedEmbedding(vec![Ok(0); 8]),
        id,
        BatchInput {
                region: input_region(100),
            },
        &config(1024, 16),
        )
        .unwrap_err();
    match &err {
        ExecError::Arena(SegmentArenaError::Exhausted { .. }) => {}
        other => panic!("unexpected {other:?}"),
    }
    assert!(err.to_string().starts_with("Arena erschöpft"));
    assert_eq!(arena.stats().live_segments, 0);
    assert_ended(&batch, id);
}
