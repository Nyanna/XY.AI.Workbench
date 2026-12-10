use crate::a::device_class::DeviceClass;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::vec::Vec;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct DeviceStats {
    /// Executed operation count per device and operation class.
    pub(crate) ops: Vec<(DeviceClass, OpClass, u64)>,
}
