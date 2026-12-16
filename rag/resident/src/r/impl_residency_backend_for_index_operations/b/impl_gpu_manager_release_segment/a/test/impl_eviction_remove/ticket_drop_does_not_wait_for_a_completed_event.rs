use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding::EnvEmbedding;
use crate::b::event_error::EventError;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_launcher_embedding::MockLauncherEmbedding;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding_fn::envEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::pn_embedding::pnEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::reservation_fn::reservation;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::result::result;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::launch_index_write::a::write_runs::a::write_embeddings_gpu::write_embeddings_gpu;
use crate::a::normalization::Normalization::None;
use std::mem::drop;
use std::result::Result::Ok;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn ticket_drop_does_not_wait_for_a_completed_event() {
    let e = envEmbedding();
    let t = write_embeddings_gpu(
        &e.register,
        &e.launcher,
        &e.lane(),
        &result(1, 4),
        &pnEmbedding(None, 4),
        DTypeD::F32,
        &reservation(64),
        )
        .unwrap();
    e.ready.store(true, SeqCst);
    assert_eq!(t.is_complete(), Ok(true));
    drop(t);
    assert_eq!(e.syncs.load(SeqCst), 0);
}
