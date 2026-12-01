use crate::e::cuda_backend::CudaBackend;
use crate::b::device_state::DeviceState;
use crate::a::mapped_root::MappedRoot;
use std::option::Option;

impl CudaBackend {
    /// Device address of the root slot of the device; the kernel reads the table root there.
    pub(crate) fn root_device_address(&self, ordinal: u32) -> Option<u64> {
        self.state(ordinal).ok().map(|s| s.root.dev)
    }
}
