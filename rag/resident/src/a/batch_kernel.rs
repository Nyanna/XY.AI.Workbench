use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum BatchKernel {
    /// `[m,k] x [k,n] -> [m,n]`
    MatMul,
    /// Same shape, element-wise.
    Add,
    /// Same shape, element-wise.
    Mul,
    /// Softmax per row.
    SoftmaxLastDim,
}
