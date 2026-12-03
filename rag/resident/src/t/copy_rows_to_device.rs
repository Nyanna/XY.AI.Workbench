use crate::a::lib_tensor::LibTensor;
use crate::t::lib_tensor_device_addr::lib_tensor_device_addr;
use candle_core::Device;
use cudarc::driver::result as drv;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

/// Enqueues the copy of `rows` rows of the contiguous F32 `[n, dim]` tensor, starting at row
/// `first`, to the device address `dst` on the tensor's stream.
pub(crate) fn copy_rows_to_device(
    tensor: &LibTensor,
    first: usize,
    rows: usize,
    dst: u64,
) -> Result<(), String> {
    let &[n, dim] = tensor.tensor.dims() else {
        return Err(format!("rows tensor has shape {:?}", tensor.tensor.dims()));
    };
    if first + rows > n {
        return Err(format!("rows {first}..{} are outside of {n} rows", first + rows));
    }
    if rows == 0 {
        return Ok(());
    }
    let Device::Cuda(cuda) = tensor.tensor.device() else {
        return Err("the rows are not on a CUDA device".to_string());
    };
    let width = dim * std::mem::size_of::<f32>();
    let src = lib_tensor_device_addr(tensor)? + (first * width) as u64;
    let stream = cuda.cuda_stream();
    stream.context().bind_to_thread().map_err(|e| e.to_string())?;
    unsafe { drv::memcpy_dtod_async(dst, src, rows * width, stream.cu_stream()) }
        .map_err(|e| e.to_string())
}
