#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::collect_sink::CollectSink;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device::FixtureDevice;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use crate::a::transfer_report::TransferReport;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device_fn::fixtureDevice;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::ids_device::idsDevice;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn only_removed_entries_produce_no_segment() {
    let source = MemSource::new(vec![None, None, None], false);
    let Some(f) = fixtureDevice(source, 1, 64) else { return };
    let report = f.transfer.load_segment_blocking(&idsDevice(0..3)).unwrap();
    assert_eq!(report, TransferReport { bytes : 0, segments : 0, entries_done : 3 });
    assert!(f.sink.segments.lock().unwrap().is_empty());
    assert!(f.transfer.ring.acquire().is_ok());
}
