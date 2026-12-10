use crate::a::addr::Addr;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::call_embedding::CallEmbedding;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_launcher_embedding::MockLauncherEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
use crate::a::variant::Variant;
use crate::b::write_kernel_args::WriteKernelArgs;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding_fn::envEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::pn_embedding::pnEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::reservation_fn::reservation;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::result::result;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::a::write_embeddings_gpu::write_embeddings_gpu;
use std::ops::Deref;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

#[test]
fn gpu_success_launches_once_then_records_the_event() {
    let e = envEmbedding();
    let res = reservation(1024);
    let r = result(3, 4);
    let t = write_embeddings_gpu(
        &e.register,
        &e.launcher,
        &e.lane(),
        &r,
        &pnEmbedding(Normalization::L2, 4),
        DType::F16,
        &res,
        )
        .unwrap();
    let calls = e.calls();
    assert_eq!(calls.len(), 1);
    let c = &calls[0];
    assert_eq!(c.symbol, "embedding_write");
    assert_eq!(c.key_dtype, DType::F32);
    assert_eq!(c.key_variant, Variant { dim : Some(4), tile : None });
    assert_eq!(
        c.args, WriteKernelArgs { num_vectors : 3, dim : 4, normalize : true, out_dtype :
        DType::F16, dst : res.addr, }
    );
    assert_eq!(c.dims, vec![3, 4]);
    assert_eq!(* e.log.lock().unwrap(), vec!["launch", "record"]);
    assert_eq!(t.is_complete(), Ok(false));
    e.ready.store(true, Ordering::SeqCst);
    assert_eq!(t.is_complete(), Ok(true));
    assert!(t.event().is_complete().unwrap());
    t.wait().unwrap();
}
