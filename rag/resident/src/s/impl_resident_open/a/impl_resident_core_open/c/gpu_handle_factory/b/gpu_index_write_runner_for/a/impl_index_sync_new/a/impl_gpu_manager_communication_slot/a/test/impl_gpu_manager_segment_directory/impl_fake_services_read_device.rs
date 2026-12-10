#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::device_origin::DEVICE_ORIGIN;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
use crate::a::lock::lock;
use std::ops::Index;
use std::vec::Vec;

impl FakeServices {
    /// Bytes of the device memory at an absolute device address.
    pub(crate) fn read_device(&self, addr: u64, len: usize) -> Vec<u8> {
        let start = (addr - DEVICE_ORIGIN) as usize;
        lock(&self.memory)[start..start + len].to_vec()
    }
}
