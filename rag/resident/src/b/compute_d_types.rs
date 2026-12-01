use crate::a::d_type::DType;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ComputeDTypes {
    pub(crate) cpu: DType,
    pub(crate) gpu: DType,
}
