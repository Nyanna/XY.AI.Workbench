use crate::f::materialized::Materialized::Device;
use crate::f::materialized::Materialized::Host;
use crate::e::device_result::DeviceResult;
use crate::f::materialized::Materialized;
use crate::d::tensor_ref::TensorRef;

impl Materialized {
    pub(crate) fn tensor(&self) -> &TensorRef {
        match self {
            Host(t) => t,
            Device(d) => d.tensor(),
        }
    }
}
