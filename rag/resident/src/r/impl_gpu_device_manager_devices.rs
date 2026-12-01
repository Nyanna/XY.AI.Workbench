use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::q::gpu_device_manager::GpuDeviceManager;

impl GpuDeviceManager {
    /// The usable devices.
    pub(crate) fn devices(&self) -> &[GpuDeviceInfo] {
        &self.infos
    }
}
