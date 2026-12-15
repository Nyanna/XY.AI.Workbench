use crate::d::event::Event;
use crate::d::gpu_kernel_error::GpuKernelError;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use crate::d::gpu_kernel_error::GpuKernelError::InvalidParams;

pub(crate) fn invalidGpu(r: Result<Event, GpuKernelError>) -> String {
    match r {
        Err(InvalidParams(m)) => m,
        other => panic!("expected InvalidParams, got {other:?}"),
    }
}
