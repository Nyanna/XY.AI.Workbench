use crate::a::d_type_d::DTypeD;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct LayoutLayout {
    pub(crate) shape: Vec<usize>,
    pub(crate) strides: Vec<usize>,
    pub(crate) dtype: DTypeD,
}

#[cfg(test)]
#[path = "test/layout_layout.rs"]
mod tests;
