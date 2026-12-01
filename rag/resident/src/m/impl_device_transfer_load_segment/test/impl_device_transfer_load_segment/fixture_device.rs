#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::collect_sink::CollectSink;
use crate::i::device_transfer::DeviceTransfer;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use std::sync::Arc;

pub(crate) struct FixtureDevice {
    pub(crate) backend: Arc<GpuBackendGpu>,
    pub(crate) sink: Arc<CollectSink>,
    pub(crate) transfer: Arc<DeviceTransfer>,
}
