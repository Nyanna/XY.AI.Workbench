#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::device_origin::DEVICE_ORIGIN;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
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
