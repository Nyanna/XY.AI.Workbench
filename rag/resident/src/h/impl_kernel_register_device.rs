use crate::a::device_handle::DeviceHandle;
use crate::g::kernel_register::KernelRegister;

impl KernelRegister {
    pub(crate) fn device(&self) -> DeviceHandle {
        self.device
    }
}
