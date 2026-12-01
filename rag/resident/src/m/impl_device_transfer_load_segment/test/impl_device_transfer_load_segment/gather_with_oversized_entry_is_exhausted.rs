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
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn gather_with_oversized_entry_is_exhausted() {
    let source = MemSource::uniform(2, 32, false);
    let Some(f) = fixtureDevice(source, 1, 16) else { return };
    assert_eq!(
        f.transfer.load_segment_blocking(& idsDevice(0..2)),
        Err(DeviceTransferError::ArenaExhausted)
    );
    assert!(f.sink.segments.lock().unwrap().is_empty());
    assert!(f.transfer.ring.acquire().is_ok(), "slot was released");
}
