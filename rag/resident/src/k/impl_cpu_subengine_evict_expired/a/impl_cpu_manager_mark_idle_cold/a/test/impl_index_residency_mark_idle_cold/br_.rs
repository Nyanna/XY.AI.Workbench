use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;

pub(crate) fn br(first: u64, count: u64, offset: u64, len: u64) -> ByteRange {
    ByteRange {
        first: EntryId(first),
        count,
        offset,
        len,
    }
}
