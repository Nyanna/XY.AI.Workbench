use crate::a::addr::Addr;
use crate::a::d_type_d::DTypeD;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WriteKernelArgs {
    pub(crate) num_vectors: u64,
    pub(crate) dim: u32,
    pub(crate) normalize: bool,
    pub(crate) out_dtype: DTypeD,
    pub(crate) dst: Addr,
}
