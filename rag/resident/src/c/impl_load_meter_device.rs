use crate::a::device_handle::DeviceHandle;
use crate::b::load_meter::LoadMeter;

impl LoadMeter {
    pub(crate) fn device(&self) -> DeviceHandle {
        self.device
    }
}
