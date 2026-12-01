use crate::a::batch_kernel::BatchKernel;

pub(crate) const ALLBatch: [BatchKernel; 4] = [
    BatchKernel::MatMul,
    BatchKernel::Add,
    BatchKernel::Mul,
    BatchKernel::SoftmaxLastDim,
];
