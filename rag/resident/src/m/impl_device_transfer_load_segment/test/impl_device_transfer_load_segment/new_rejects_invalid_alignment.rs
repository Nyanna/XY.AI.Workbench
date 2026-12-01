#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::collect_sink::CollectSink;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use crate::a::transfer_config::TransferConfig;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::backend_device::backendDevice;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn new_rejects_invalid_alignment() {
    let Some(backend) = backendDevice() else { return };
    let source = MemSource::uniform(1, 16, false);
    for align in [0u64, 3, 512] {
        let result = DeviceTransfer::new(
            source.clone(),
            Arc::clone(&backend),
            Arc::new(StagingRing::new(1, 16).unwrap()),
            Arc::new(CollectSink::default()),
            TransferConfig { align },
        );
        assert_eq!(result.err(), Some(DeviceTransferError::InvalidConfig));
    }
}
