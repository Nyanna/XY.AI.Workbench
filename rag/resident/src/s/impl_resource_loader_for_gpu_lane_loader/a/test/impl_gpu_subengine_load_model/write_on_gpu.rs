use crate::a::addr::Addr;
use crate::a::centroid_id::CentroidId;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type::DTypeD;
use crate::a::driver_write_launcher::DriverWriteLauncher;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::b::event_error::EventError;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::i::gpu_shared::GpuShared;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::a::pooling::Pooling;
use crate::c::reservation::Reservation;
use crate::a::slot_kernel::SlotKernel;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::order_after_candle::order_after_candle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::real_gpu::real_gpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::register_write_kernel;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::a::write_embeddings_gpu::write_embeddings_gpu;
use candle_core::Device;
use candle_core::Tensor;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::option::Option::None;
use std::vec::Vec;
use crate::a::pooling::Pooling::Mean;
use cudarc::driver::result::free_sync;
use cudarc::driver::result::malloc_sync;
use cudarc::driver::result::memcpy_dtoh_sync;
use cudarc::driver::result::memset_d8_sync;

/// Writes `rows` (row-major, `dim` wide) through the write kernel on a real lane and returns
/// the bytes of the destination slot.
pub(crate) fn write_on_gpu(rows: &[f32], dim: usize, normalization: Normalization, out: DTypeD) -> Vec<u8> {
    let (shared, _manager) = real_gpu();
    register_write_kernel(&shared.kernels).unwrap();
    let (_backend, lane) = gpu_laneGpuLane();
    let device = Device::new_cuda(0).unwrap();
    let n = rows.len() / dim;
    let tensor = Tensor::from_vec(rows.to_vec(), (n, dim), &device).unwrap();
    let result = LibTensor { tensor, borrowed: false };
    let bytes = n * dim * out.size_in_bytes();
    let ctx = CudaContext::new(0).unwrap();
    ctx.bind_to_thread().unwrap();
    let dst = unsafe { malloc_sync(bytes) }.unwrap();
    unsafe { memset_d8_sync(dst, 0, bytes) }.unwrap();
    let slot = Reservation {
        slot: SlotKernel(0),
        entry: EntryRef { entry: EntryId(1), section: 0 },
        tokens: 1,
        centroid: None,
        addr: Addr(dst),
        target: 0..bytes as u64,
        writer_id: 0,
    };
    let norm = PoolNorm { pooling: Mean, normalization, dim };
    let written = order_after_candle(&device, &lane)
        .map_err(|e| format!("ordering: {e}"))
        .and_then(|()| {
            write_embeddings_gpu(&shared.kernels, &DriverWriteLauncher, &lane, &result, &norm, out, &slot)
                .map_err(|e| format!("write: {e:?}"))
        })
        .and_then(|ticket| ticket.wait().map_err(|e| format!("event: {e:?}")));
    ctx.bind_to_thread().unwrap();
    let mut got = vec![0u8; bytes];
    let copied = unsafe { memcpy_dtoh_sync(&mut got, dst) };
    let _ = unsafe { free_sync(dst) };
    written.unwrap();
    copied.unwrap();
    got
}
