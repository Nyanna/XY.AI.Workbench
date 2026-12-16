use crate::a::batch_kernel::BatchKernel;

impl BatchKernel {
    /// Kernel name used by the library adapter.
    pub(crate) fn name(&self) -> &'static str {
        match self {
            BatchKernel::MatMul => "matmul",
            BatchKernel::Add => "add",
            BatchKernel::Mul => "mul",
            BatchKernel::SoftmaxLastDim => "softmax_last_dim",
        }
    }
}
