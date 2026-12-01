use crate::e::device_result::DeviceResult;
use crate::d::tensor_ref::TensorRef;

impl DeviceResult {
    pub(crate) fn tensor(&self) -> &TensorRef {
        &self.tensor
    }
}
