use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;

impl Lane {
    pub(crate) fn device(&self) -> DeviceHandle {
        self.cfg.device
    }
}
