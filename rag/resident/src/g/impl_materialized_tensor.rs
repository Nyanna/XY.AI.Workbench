use crate::e::device_result::DeviceResult;
use crate::f::materialized::Materialized;
use crate::d::tensor_ref::TensorRef;

impl Materialized {
    pub(crate) fn tensor(&self) -> &TensorRef {
        match self {
            Materialized::Host(t) => t,
            Materialized::Device(d) => d.tensor(),
        }
    }
}
