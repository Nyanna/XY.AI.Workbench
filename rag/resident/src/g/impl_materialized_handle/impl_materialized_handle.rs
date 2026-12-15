use crate::e::device_result::DeviceResult;
use crate::f::materialized::Materialized;
use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::f::materialized::Materialized::Device;
use crate::f::materialized::Materialized::Host;

impl Materialized {
    /// `Some` only for `Device`.
    pub(crate) fn handle(&self) -> Option<RegionHandle> {
        match self {
            Host(_) => None,
            Device(d) => Some(d.handle()),
        }
    }
}
