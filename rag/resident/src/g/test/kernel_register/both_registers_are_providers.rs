use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::e::kernel_provider::KernelProvider;
use crate::g::kernel_register::KernelRegister;

#[test]
fn both_registers_are_providers() {
    fn is_provider<T: KernelProvider>() {}
    is_provider::<CpuKernelRegister>();
    is_provider::<KernelRegister>();
}
