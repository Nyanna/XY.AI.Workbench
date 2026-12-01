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
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::gate_embedding::GateEmbedding;
use crate::b::region_handle::RegionHandle;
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
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc::channel;
use std::thread;

#[test]
fn same_id_concurrently_is_busy() {
    let arena = Arc::new(arenaEmbedding(1 << 20));
    let (entered_tx, entered_rx) = channel();
    let (resume_tx, resume_rx) = channel();
    let gate = Arc::new(GateEmbedding {
        entered: Mutex::new(entered_tx),
        resume: Mutex::new(resume_rx),
    });
    let batch = Arc::new(BatchInterface::new(gate));
    let id = batch.begin(specEmbedding(), BatchMode::Normal).unwrap();
    let first = {
        let (arena, batch) = (Arc::clone(&arena), Arc::clone(&batch));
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
        })
    };
    entered_rx.recv().unwrap();
    let err = execute_embedding_batch(
        &batch,
        &arena,
        &fixedEmbedding(vec![]),
        id,
        BatchInput {
                region: input_region(64),
            },
        &config(512, 2),
        )
        .unwrap_err();
    assert_eq!(err, ExecError::Batch(BatchErrorKernel::Busy));
    resume_tx.send(()).unwrap();
    let ok = first.join().unwrap().unwrap();
    assert_eq!(ok.hits, 3);
    assert_eq!(arena.stats().live_segments, 1);
}
