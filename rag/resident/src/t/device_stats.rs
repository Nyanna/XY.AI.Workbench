use crate::t::device_class::DeviceClass;
use crate::t::op_class::OpClass;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeviceStats {
    /// Executed operation count per device and operation class.
    pub ops: Vec<(DeviceClass, OpClass, u64)>,
}
