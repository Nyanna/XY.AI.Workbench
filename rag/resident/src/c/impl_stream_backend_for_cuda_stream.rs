use crate::a::cu_event_cuda::CuEventCuda;
use crate::b::cuda_stream::CudaStreamCuda;
use crate::a::gpu_event_backend::GpuEventBackend;
use crate::b::stream_backend::StreamBackend;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use crate::a::text_cuda::textCuda;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use libc::c_void;
use std::any::Any;
use std::boxed::Box;
use std::marker::Send;
use std::mem::drop;
use std::ops::FnOnce;
use std::option::Option::Some;
use std::option::Option;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use cudarc::driver::result::stream::launch_host_function;

impl StreamBackend for CudaStreamCuda {
    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    fn notify_on_complete(&self, f: Box<dyn FnOnce() + Send>) -> Result<bool, String> {
        self.owner.ctx.bind_to_thread().map_err(textCuda)?;
        let arg = Box::into_raw(Box::new(f)).cast::<c_void>();
        match unsafe {
            launch_host_function(self.owner.raw, run_callback, arg)
        } {
            Ok(()) => Ok(true),
            Err(e) => {
                drop(unsafe { Box::from_raw(arg.cast::<Box<dyn FnOnce() + Send>>()) });
                Err(textCuda(e))
            }
        }
    }

    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        Ok(Box::new(self.owner.record()?))
    }
}

unsafe extern "C" fn run_callback(arg: *mut c_void) {
    let callback = *Box::from_raw(arg.cast::<Box<dyn FnOnce() + Send>>());
    let _ = catch_unwind(AssertUnwindSafe(callback));
}
