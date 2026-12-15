use crate::a::lib_tensor::LibTensor;
use candle_core::DType;
use candle_core::Storage;
use cudarc::driver::DevicePtr;
use std::cmp::PartialEq;
use std::ops::Deref;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use candle_core::Storage::Cuda;
use std::mem::size_of;

/// Device address of the first element of a contiguous F32 tensor on a CUDA device.
pub(crate) fn lib_tensor_device_addr(tensor: &LibTensor) -> Result<u64, String> {
    let (storage, layout) = tensor.tensor.storage_and_layout();
    if !layout.is_contiguous() {
        return Err("the tensor is not contiguous".to_string());
    }
    if tensor.tensor.dtype() != DType::F32 {
        return Err(format!("the tensor holds {:?}, expected F32", tensor.tensor.dtype()));
    }
    let Cuda(cuda) = &*storage else {
        return Err("the tensor is not on a CUDA device".to_string());
    };
    let slice = cuda.as_cuda_slice::<f32>().map_err(|e| e.to_string())?;
    let stream = cuda.device.cuda_stream();
    let (base, _sync) = slice.device_ptr(&stream);
    Ok(base + (layout.start_offset() * size_of::<f32>()) as u64)
}

#[cfg(test)]
#[path = "test/lib_tensor_device_addr.rs"]
mod tests;
