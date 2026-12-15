use crate::a::batch_kernel::BatchKernel;

pub(crate) const ALLBatch: [BatchKernel; 4] = [
    MatMul,
    Add,
    Mul,
    SoftmaxLastDim,
];
