use crate::e::device_result::DeviceResult;
use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;

impl DeviceResult {
    pub(crate) fn new(handle: RegionHandle, tensor: TensorRef) -> DeviceResult {
        DeviceResult { handle, tensor }
    }
}
