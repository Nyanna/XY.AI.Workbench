use crate::e::flight_kernel::FlightKernel;
use crate::c::gpu_kernel::GpuKernel;
use std::sync::Arc;

pub(crate) enum SlotKernelRegister {
    Ready(Arc<GpuKernel>),
    Pending(Arc<FlightKernel>),
}
