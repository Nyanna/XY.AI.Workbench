use crate::d::build_result::BuildResult;
use crate::e::flight_kernel::FlightKernel;
use crate::c::gpu_kernel::GpuKernel;
use crate::a::kernel_error::KernelError;
use crate::a::lock::lock;
use std::ops::DerefMut;
use std::option::Option::Some;

impl FlightKernel {
    pub(crate) fn complete(&self, result: BuildResult) {
        *lock(&self.result) = Some(result);
        self.ready.notify_all();
    }
}
