use crate::a::batch_kernel::BatchKernel;

impl BatchKernel {
    pub(crate) fn arity(&self) -> usize {
        match self {
            MatMul | Add | Mul => 2,
            SoftmaxLastDim => 1,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_batch_kernel_arity.rs"]
mod tests;
