use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DType;
use crate::a::device_block::DeviceBlock;
use crate::b::layout::Layout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_gpu_backend_gpu_wrap_tensor::a::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use candle_core::CudaDevice;
use candle_core::CudaStorage;
use candle_core::Shape;
use candle_core::Storage;
use candle_core::Tensor;
use candle_core::cuda_backend::CudaStorageSlice;
use candle_core::op::BackpropOp;
use std::clone::Clone;
use std::convert::From;
use std::result::Result::Ok;
use std::result::Result;

/// # Safety
/// The block and its context must outlive the tensor, every view and every reference to it.
/// The caller has already verified the generation and validity of the handle.
pub(crate) unsafe fn wrap_region(
    block: &DeviceBlock,
    region: &RegionHandle,
    layout: &Layout,
) -> Result<LibTensor, AdapterError> {
    validate_wrap(block.len_bytes, block.base_addr, region, layout)?;
    let addr = block.base_addr + region.offset();
    let tensor = wrap_device_memory(&block.device, addr, layout)?;
    Ok(LibTensor {
        tensor,
        borrowed: true,
    })
}

pub(crate) unsafe fn wrap_device_memory(
    device: &CudaDevice,
    addr: u64,
    layout: &Layout,
) -> Result<Tensor, AdapterError> {
    use candle_core::cuda_backend::CudaStorageSlice;
    use candle_core::op::BackpropOp;
    use candle_core::{CudaStorage, Shape, Storage};
    let stream = device.cuda_stream();
    let ptr = addr as cudarc::driver::sys::CUdeviceptr;
    let n = layout.elem_count();
    let slice = match layout.dtype() {
        DType::F32 => CudaStorageSlice::F32(stream.upgrade_device_ptr::<f32>(ptr, n)),
        DType::F16 => {
            CudaStorageSlice::F16(stream.upgrade_device_ptr::<half::f16>(ptr, n))
        }
        DType::BF16 => {
            CudaStorageSlice::BF16(stream.upgrade_device_ptr::<half::bf16>(ptr, n))
        }
        DType::U8 => CudaStorageSlice::U8(stream.upgrade_device_ptr::<u8>(ptr, n)),
        DType::U32 => CudaStorageSlice::U32(stream.upgrade_device_ptr::<u32>(ptr, n)),
        DType::I64 => CudaStorageSlice::I64(stream.upgrade_device_ptr::<i64>(ptr, n)),
    };
    let storage = Storage::Cuda(CudaStorage {
        slice,
        device: device.clone(),
    });
    let shape = Shape::from(layout.shape().to_vec());
    let tensor = Tensor::from_storage(storage, shape, BackpropOp::none(), false);
    std::mem::forget(tensor.clone());
    Ok(tensor)
}
