use crate::b::builtin_kernel::BuiltinKernel;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::a::d_type::DTypeD;
use crate::a::isa::Isa;
use crate::a::kernel_error::KernelError;
use crate::a::metric::Metric;
use std::sync::Arc;
use crate::a::metric::Metric::Dot;
use crate::a::metric::Metric::NegL2Sq;

impl CpuKernelRegister {
    pub(crate) fn with_builtin() -> Self {
        let register = Self::new();
        let isa = Isa::detect();
        for metric in [Dot, NegL2Sq] {
            let kernel: Arc<dyn CpuScoreKernel> = Arc::new(BuiltinKernel {
                metric,
                isa,
            });
            register
                .register(metric.kernel_name(), DTypeD::F32, kernel)
                .expect("builtin kernel names are unique");
        }
        register
    }
}

#[cfg(test)]
#[path = "test/impl_cpu_kernel_register_with_builtin.rs"]
mod tests;
