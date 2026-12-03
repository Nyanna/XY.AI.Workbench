use crate::a::addr::Addr;
use crate::a::d_type::DType;
use crate::a::entry_id::EntryId;
use crate::a::lib_tensor::LibTensor;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::slot_kernel::SlotKernel;
use crate::b::entry_ref::EntryRef;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
use crate::i::register_write_kernel::register_write_kernel::register_write_kernel;
use crate::i::write_embeddings_gpu::write_embeddings_gpu::write_embeddings_gpu;
use crate::t::driver_write_launcher::DriverWriteLauncher;
use crate::t::order_after_candle::order_after_candle;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use crate::t::resident_fixtures::real_gpu::real_gpu;
use candle_core::Device;
use candle_core::Tensor;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use std::option::Option::None;

/// Writes `rows` (row-major, `dim` wide) through the write kernel on a real lane and returns
/// the bytes of the destination slot.
pub(crate) fn write_on_gpu(rows: &[f32], dim: usize, normalization: Normalization, out: DType) -> Vec<u8> {
    let (shared, _manager) = real_gpu();
    register_write_kernel(&shared.kernels).unwrap();
    let (_backend, lane) = gpu_lane();
    let device = Device::new_cuda(0).unwrap();
    let n = rows.len() / dim;
    let tensor = Tensor::from_vec(rows.to_vec(), (n, dim), &device).unwrap();
    let result = LibTensor { tensor, borrowed: false };
    let bytes = n * dim * out.size_in_bytes();
    let ctx = CudaContext::new(0).unwrap();
    ctx.bind_to_thread().unwrap();
    let dst = unsafe { drv::malloc_sync(bytes) }.unwrap();
    unsafe { drv::memset_d8_sync(dst, 0, bytes) }.unwrap();
    let slot = Reservation {
        slot: SlotKernel(0),
        entry: EntryRef { entry: EntryId(1), section: 0 },
        tokens: 1,
        centroid: None,
        addr: Addr(dst),
        target: 0..bytes as u64,
        writer_id: 0,
    };
    let norm = PoolNorm { pooling: Pooling::Mean, normalization, dim };
    let written = order_after_candle(&device, &lane)
        .map_err(|e| format!("ordering: {e}"))
        .and_then(|()| {
            write_embeddings_gpu(&shared.kernels, &DriverWriteLauncher, &lane, &result, &norm, out, &slot)
                .map_err(|e| format!("write: {e:?}"))
        })
        .and_then(|ticket| ticket.wait().map_err(|e| format!("event: {e:?}")));
    ctx.bind_to_thread().unwrap();
    let mut got = vec![0u8; bytes];
    let copied = unsafe { drv::memcpy_dtoh_sync(&mut got, dst) };
    let _ = unsafe { drv::free_sync(dst) };
    written.unwrap();
    copied.unwrap();
    got
}
