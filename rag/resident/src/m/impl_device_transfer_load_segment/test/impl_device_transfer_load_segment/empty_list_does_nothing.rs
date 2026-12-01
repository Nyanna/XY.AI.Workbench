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
use crate::a::transfer_report::TransferReport;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device_fn::fixtureDevice;
use std::default::Default;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn empty_list_does_nothing() {
    let Some(f) = fixtureDevice(MemSource::uniform(4, 32, true), 2, 64) else { return };
    assert_eq!(f.transfer.load_segment_blocking(& []), Ok(TransferReport::default()));
    assert_eq!(f.transfer.load_mapped_blocking(& []), Ok(TransferReport::default()));
    assert!(f.sink.segments.lock().unwrap().is_empty());
}
