use crate::e::flight_kernel::FlightKernel;
use crate::c::gpu_kernel::GpuKernel;
use crate::a::kernel_error::KernelError;
use std::option::Option::None;
use std::sync::Condvar;
use std::sync::Mutex;

impl FlightKernel {
    pub(crate) fn new() -> FlightKernel {
        FlightKernel {
            result: Mutex::new(None),
            ready: Condvar::new(),
        }
    }
}
