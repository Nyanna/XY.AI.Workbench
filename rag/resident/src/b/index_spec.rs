use crate::a::d_type_d::DTypeD;
use crate::a::slot_class::SlotClass;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IndexSpec {
    pub(crate) class: SlotClass,
    pub(crate) dim: u32,
    pub(crate) dtype: DTypeD,
    pub(crate) segment_bytes: u64,
}
