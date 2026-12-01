use crate::a::device_handle::DeviceHandle;
use crate::c::tiled_max_sim::TiledMaxSim;

impl TiledMaxSim {
    fn device(&self) -> DeviceHandle {
        self.device
    }
}
