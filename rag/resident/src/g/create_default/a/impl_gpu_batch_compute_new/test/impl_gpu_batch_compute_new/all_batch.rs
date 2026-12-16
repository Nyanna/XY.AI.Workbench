use crate::a::batch_kernel::BatchKernel::Add;
use crate::a::batch_kernel::BatchKernel::MatMul;
use crate::a::batch_kernel::BatchKernel::Mul;
use crate::a::batch_kernel::BatchKernel::SoftmaxLastDim;
use crate::a::batch_kernel::BatchKernel;

pub(crate) const ALLBatch: [BatchKernel; 4] = [
    MatMul,
    Add,
    Mul,
    SoftmaxLastDim,
];
