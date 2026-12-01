use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device::FixtureDevice;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::a::transfer_report::TransferReport;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device_fn::fixtureDevice;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::ids_device::idsDevice;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn mapped_without_data_falls_back_to_gather() {
    let source = MemSource::new(vec![None, None], false);
    let Some(f) = fixtureDevice(source, 1, 64) else { return };
    let report = f.transfer.load_mapped_blocking(&idsDevice(0..2)).unwrap();
    assert_eq!(report, TransferReport { bytes : 0, segments : 0, entries_done : 2 });
}
