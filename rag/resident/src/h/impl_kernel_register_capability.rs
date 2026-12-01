use crate::a::compute_capability::ComputeCapability;
use crate::g::kernel_register::KernelRegister;
use std::option::Option;

impl KernelRegister {
    pub(crate) fn capability(&self) -> Option<ComputeCapability> {
        self.capability
    }
}
