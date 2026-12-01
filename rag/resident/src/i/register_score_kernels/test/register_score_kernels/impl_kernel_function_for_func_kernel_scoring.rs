#[cfg(test)]
use crate::i::register_score_kernels::register_score_kernels::tests::func_kernel_scoring::FuncKernelScoring;
use crate::a::kernel_function::KernelFunction;
use std::any::Any;

impl KernelFunction for FuncKernelScoring {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        &self.0
    }
}
