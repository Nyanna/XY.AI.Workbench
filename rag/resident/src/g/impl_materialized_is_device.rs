use crate::e::device_result::DeviceResult;
use crate::f::materialized::Materialized;

impl Materialized {
    pub(crate) fn is_device(&self) -> bool {
        matches!(self, Materialized::Device(_))
    }
}
