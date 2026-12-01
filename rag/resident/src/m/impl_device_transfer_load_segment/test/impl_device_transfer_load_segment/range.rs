use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::id_device::idDevice;
use crate::b::byte_range::ByteRange as IndexByteRange;

pub(crate) fn range(first: u64, count: u64, offset: u64, len: u64) -> IndexByteRange {
    IndexByteRange {
        first: idDevice(first),
        count,
        offset,
        len,
    }
}
