use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::e::index_arena_source::IndexArenaSource;
use crate::d::segment_sink_device_transfer::SegmentSinkDeviceTransfer;
use crate::g::staging_ring::StagingRing;
use crate::a::transfer_config::TransferConfig;
use crate::j::impl_device_transfer_new::a::check_config::check_config;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl DeviceTransfer {
    pub(crate) fn new(
        source: Arc<dyn IndexArenaSource>,
        backend: Arc<GpuBackendGpu>,
        ring: Arc<StagingRing>,
        sink: Arc<dyn SegmentSinkDeviceTransfer>,
        config: TransferConfig,
    ) -> Result<DeviceTransfer, DeviceTransferError> {
        check_config(&config)?;
        Ok(DeviceTransfer {
            source,
            backend,
            ring,
            sink,
            config,
        })
    }
}
