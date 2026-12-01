use crate::f::allocator::Allocator;
use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use crate::m::execute_embedding_batch::a::batch_input::BatchInput;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::m::execute_embedding_batch::a::batch_success::BatchSuccess;
use crate::m::execute_embedding_batch::a::exec_config::ExecConfig;
use crate::e::exec_error::ExecError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::fixed_embedding::FixedEmbedding;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::script_embedding::ScriptEmbedding;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::arena_embedding::arenaEmbedding;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::config::config;
use crate::m::execute_embedding_batch::execute_embedding_batch::execute_embedding_batch;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::fixed_embedding_fn::fixedEmbedding;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::input_region::input_region;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::spec_embedding::specEmbedding;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn different_ids_run_in_parallel_threads() {
    let arena = Arc::new(arenaEmbedding(1 << 22));
    let script = Arc::new(ScriptEmbedding::default());
    let batch = Arc::new(BatchInterface::new(Arc::clone(&script)));
    let mut workers = Vec::new();
    for _ in 0..4 {
        let id = batch.begin(specEmbedding(), BatchMode::Normal).unwrap();
        let (arena, batch) = (Arc::clone(&arena), Arc::clone(&batch));
        workers
            .push(
                thread::spawn(move || {
                    execute_embedding_batch(
                        &batch,
                        &arena,
                        &fixedEmbedding(vec![]),
                        id,
                        BatchInput {
                            region: input_region(64),
                        },
                        &config(512, 2),
                    )
                }),
            );
    }
    for w in workers {
        let ok = w.join().unwrap().unwrap();
        assert_eq!(ok.regions.len(), 1);
    }
    assert_eq!(arena.stats().live_segments, 4);
}
