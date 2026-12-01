use crate::a::device_kind::DeviceKind;
use crate::j::subengine_handle::SubengineHandle;

impl SubengineHandle {
    pub(crate) fn device(&self) -> DeviceKind {
        self.device
    }
}
