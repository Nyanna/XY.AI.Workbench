use crate::e::device_result::DeviceResult;
use crate::f::materialized::Materialized;
use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Materialized {
    /// `Some` only for `Device`.
    pub(crate) fn handle(&self) -> Option<RegionHandle> {
        match self {
            Materialized::Host(_) => None,
            Materialized::Device(d) => Some(d.handle()),
        }
    }
}
