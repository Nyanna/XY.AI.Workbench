use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device::FixtureDevice;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::a::transfer_report::TransferReport;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device_fn::fixtureDevice;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::free_all::free_all;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::ids_device::idsDevice;
use std::option::Option::Some;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn async_variants_run_in_blocking_pool() {
    let source = MemSource::uniform(4, 32, true);
    let Some(f) = fixtureDevice(source, 2, 64) else { return };
    let report = f.transfer.load_segment(idsDevice(0..4)).await.unwrap();
    assert_eq!(report.segments, 1);
    assert_eq!(report.entries_done, 4);
    free_all(&f);
    if f.backend.mapped_device_addr().is_some() {
        let report = f.transfer.load_mapped(idsDevice(0..2)).await.unwrap();
        assert_eq!(report.segments, 1);
        free_all(&f);
    }
}
