use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::a::d_type_d::DTypeD;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::e::kernel_provider::KernelProvider;
use crate::c::kernel_state::KernelState;
use crate::b::live_kernel::LiveKernel;
use crate::a::variant::Variant;
use crate::a::lock::lock;
use crate::d::kernel_enum::Kernel::Cpu;
use std::result::Result;
use std::string::ToString;
use std::time::Instant;

impl KernelProvider for CpuKernelRegister {
    fn is_resident(&self, name: &str, dtype: DTypeD) -> bool {
        lock(&self.state).live.contains_key(&(name.to_string(), dtype))
    }

    fn request(
        &self,
        name: &str,
        dtype: DTypeD,
        _variant: Variant,
    ) -> Result<Kernel, KernelError> {
        self.request_at(name, dtype, Instant::now()).map(Cpu)
    }
}
