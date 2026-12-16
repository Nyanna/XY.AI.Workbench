use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::call_embedding::CallEmbedding;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding::EnvEmbedding;
use crate::b::event_error::EventError;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_launcher_embedding::MockLauncherEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding_fn::envEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::pn_embedding::pnEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::reservation_fn::reservation;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::result::result;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::launch_index_write::a::write_runs::a::write_embeddings_gpu::write_embeddings_gpu;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread::spawn;
use std::vec::Vec;

#[test]
fn gpu_writes_from_many_threads_with_separate_lanes() {
    let e = Arc::new(envEmbedding());
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let e = e.clone();
            spawn(move || {
                for _ in 0..20 {
                    let t = write_embeddings_gpu(
                        &e.register,
                        &e.launcher,
                        &e.lane(),
                        &result(2, 4),
                        &pnEmbedding(Normalization::L2, 4),
                        DTypeD::F16,
                        &reservation(64),
                        )
                        .unwrap();
                    t.wait().unwrap();
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(e.calls().len(), 160);
}
