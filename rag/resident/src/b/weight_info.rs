use crate::a::d_type_d::DTypeD;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WeightInfo {
    pub(crate) name: String,
    pub(crate) dtype: DTypeD,
    pub(crate) shape: Vec<usize>,
    /// Byte range relative to the start of the data section: [begin, end)
    pub(crate) data_begin: u64,
    pub(crate) data_end: u64,
}
