#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::collect_sink::CollectSink;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device::FixtureDevice;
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
use std::option::Option;
use std::sync::Arc;

pub(crate) fn fixtureDevice(source: Arc<MemSource>, slots: usize, slot_size: usize) -> Option<FixtureDevice> {
    let backend = backendDevice()?;
    let sink = Arc::new(CollectSink::default());
    let ring = Arc::new(StagingRing::pinned(&backend, slots, slot_size).unwrap());
    let transfer = Arc::new(
        DeviceTransfer::new(
                source,
                Arc::clone(&backend),
                ring,
                sink.clone(),
                TransferConfig::default(),
            )
            .unwrap(),
    );
    Some(FixtureDevice { backend, sink, transfer })
}
