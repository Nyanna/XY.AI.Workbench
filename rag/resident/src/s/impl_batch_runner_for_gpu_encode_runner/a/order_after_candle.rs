use crate::b::cuda_stream::CudaStreamCuda;
use crate::e::lane::Lane;
use crate::b::stream_backend::StreamBackend;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use candle_core::Device;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys::CUevent_wait_flags_enum as CUevent_wait_flags;
use cudarc::driver::sys;
use std::option::Option::None;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use candle_core::Device::Cuda;
use cudarc::driver::result::stream::wait_event;

/// Work enqueued on `lane` after this call waits for all work enqueued so far on the Candle
/// stream of `device`. Candle runs on its own stream in the same primary context.
pub(crate) fn order_after_candle(device: &Device, lane: &Lane) -> Result<(), String> {
    let Cuda(cuda) = device else {
        return Ok(());
    };
    let stream = lane.stream().ok_or_else(|| "lane has no stream".to_string())?;
    let target = stream
        .as_any()
        .and_then(|any| any.downcast_ref::<CudaStreamCuda>())
        .ok_or_else(|| "lane stream was not created by the CUDA backend".to_string())?;
    let event = cuda.cuda_stream().record_event(None).map_err(|e| e.to_string())?;
    target.owner.ctx.bind_to_thread().map_err(|e| e.to_string())?;
    unsafe {
        wait_event(
            target.owner.raw,
            event.cu_event(),
            sys::CUevent_wait_flags::CU_EVENT_WAIT_DEFAULT,
        )
    }
    .map_err(|e| e.to_string())
}
