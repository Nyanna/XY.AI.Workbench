use crate::c::gpu_kernel::GpuKernel;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::f::slot_kernel_register::SlotKernelRegister;
use crate::a::lock::lock;
use std::iter::Iterator;

impl KernelRegister {
    pub(crate) fn len(&self) -> usize {
        lock(&self.slots).values().filter(|s| matches!(s, SlotKernelRegister::Ready(_))).count()
    }
}
