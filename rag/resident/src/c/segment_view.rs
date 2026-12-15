use crate::a::d_type_d::DTypeD;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::a::slot_class::SlotClass;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SegmentView {
    pub(crate) region: RegionHandle,
    pub(crate) slot_count: u32,
    pub(crate) class: SlotClass,
    pub(crate) dim: u32,
    pub(crate) dtype: DTypeD,
    pub(crate) generation: Generation,
    pub(crate) slot_bytes: u32,
}
