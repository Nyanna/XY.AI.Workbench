use crate::e::device_result::DeviceResult;
use crate::b::region_handle::RegionHandle;

impl DeviceResult {
    pub(crate) fn handle(&self) -> RegionHandle {
        self.handle
    }
}
