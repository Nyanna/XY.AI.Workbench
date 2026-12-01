use crate::a::device_handle::DeviceHandle;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;

impl SubengineCore {
    pub(crate) fn device(&self) -> DeviceHandle {
        self.cfg.device
    }
}
