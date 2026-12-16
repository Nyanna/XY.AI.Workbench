use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::q::gpu_device_manager::GpuDeviceManager;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn ordinals(manager: &GpuDeviceManager) -> Vec<u32> {
    manager.devices().iter().map(|d| d.ordinal).collect()
}
