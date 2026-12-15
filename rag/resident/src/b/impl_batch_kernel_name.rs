use crate::a::batch_kernel::BatchKernel;

impl BatchKernel {
    /// Kernel name used by the library adapter.
    pub(crate) fn name(&self) -> &'static str {
        match self {
            MatMul => "matmul",
            Add => "add",
            Mul => "mul",
            SoftmaxLastDim => "softmax_last_dim",
        }
    }
}
