use crate::f::allocator::Allocator;
use crate::a::arena_kind::ArenaKind;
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
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::c::used_range::UsedRange;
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
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::hits::hits;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::input_region::input_region;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::partial::partial;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::scripted_embedding::scriptedEmbedding;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::result::Result::Ok;

#[test]
fn partials_resume_behind_processed_bytes() {
    let arena = arenaEmbedding(1 << 20);
    let script = scriptedEmbedding(vec![partial(), partial(), hits(9)]);
    let (batch, id) = begun(&script);
    let ok = execute_embedding_batch(
        &batch,
        &arena,
        &fixedEmbedding(vec![Ok(100), Ok(50)]),
        id,
        BatchInput {
                region: input_region(1000),
            },
        &config(512, 4),
        )
        .unwrap();
    assert_eq!(ok.partials, 2);
    assert_eq!(ok.hits, 9);
    assert_eq!(ok.regions.len(), 3);
    assert_eq!(ok.ranges.len(), 3);
    let seen = script.inputs.lock().unwrap().clone();
    assert_eq!(seen.len(), 3);
    assert_eq!((seen[0].offset(), seen[0].len()), (4096, 1000));
    assert_eq!((seen[1].offset(), seen[1].len()), (4196, 900));
    assert_eq!((seen[2].offset(), seen[2].len()), (4246, 850));
    assert_eq!(seen[2].arena(), ArenaKind::MappedHost);
    for (r, s) in ok.ranges.iter().zip(&ok.regions) {
        assert_eq!(r.region.offset(), s.offset);
    }
    assert_eq!(arena.stats().live_segments, 3);
    assert_ended(&batch, id);
}
