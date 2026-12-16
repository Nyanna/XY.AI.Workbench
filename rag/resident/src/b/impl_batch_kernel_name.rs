use crate::a::batch_kernel::BatchKernel::Add;
use crate::a::batch_kernel::BatchKernel::MatMul;
use crate::a::batch_kernel::BatchKernel::Mul;
use crate::a::batch_kernel::BatchKernel::SoftmaxLastDim;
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
