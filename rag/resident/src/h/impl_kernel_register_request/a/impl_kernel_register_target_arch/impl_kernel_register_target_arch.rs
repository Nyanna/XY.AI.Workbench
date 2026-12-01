use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;
use crate::g::kernel_register::KernelRegister;
use crate::h::impl_kernel_register_request::a::impl_kernel_register_target_arch::a::arch_level_for::arch_level_for;
use std::option::Option;

impl KernelRegister {
    pub(crate) fn target_arch(&self) -> Option<ArchLevel> {
        self.capability.map(arch_level_for)
    }
}
