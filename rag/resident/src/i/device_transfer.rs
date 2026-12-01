use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::e::index_arena_source::IndexArenaSource;
use crate::d::segment_sink_device_transfer::SegmentSinkDeviceTransfer;
use crate::g::staging_ring::StagingRing;
use crate::a::transfer_config::TransferConfig;
use std::sync::Arc;

/// Moves index entries from the host index arena into VRAM segments and reports them to a sink.
pub(crate) struct DeviceTransfer {
    pub(crate) source: Arc<dyn IndexArenaSource>,
    pub(crate) backend: Arc<GpuBackendGpu>,
    pub(crate) ring: Arc<StagingRing>,
    pub(crate) sink: Arc<dyn SegmentSinkDeviceTransfer>,
    pub(crate) config: TransferConfig,
}

#[cfg(test)]
#[path = "test/device_transfer.rs"]
mod tests;
