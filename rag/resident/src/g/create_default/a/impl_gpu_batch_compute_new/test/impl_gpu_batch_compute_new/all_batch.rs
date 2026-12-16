use crate::a::batch_kernel::BatchKernel;
use crate::a::batch_kernel::BatchKernel::Add;
use crate::a::batch_kernel::BatchKernel::MatMul;
use crate::a::batch_kernel::BatchKernel::Mul;
use crate::a::batch_kernel::BatchKernel::SoftmaxLastDim;

pub(crate) const ALLBatch: [BatchKernel; 4] = [
    MatMul,
    Add,
    Mul,
    SoftmaxLastDim,
];
