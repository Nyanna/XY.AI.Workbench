use crate::d::build_result::BuildResult;
use crate::e::flight_kernel::FlightKernel;
use crate::c::gpu_kernel::GpuKernel;
use crate::a::kernel_error::KernelError;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option::Some;

impl FlightKernel {
    pub(crate) fn wait(&self) -> BuildResult {
        let mut guard = lock(&self.result);
        loop {
            if let Some(r) = guard.as_ref() {
                return r.clone();
            }
            guard = self.ready.wait(guard).unwrap_or_else(|e| e.into_inner());
        }
    }
}
