use crate::a::extent::Extent;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum VariableRepr {
    Offsets(Vec<u64>),
    Extents { by_slot: Vec<Extent>, sorted: Vec<(u64, u64, u32)> },
}
