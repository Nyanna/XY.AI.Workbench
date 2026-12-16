use crate::a::entry_id::EntryId;
use crate::b::ring_entry::RingEntry;
use crate::a::stamp::Stamp;

pub(crate) fn entry(id: u64, stale: bool) -> RingEntry {
    RingEntry { entry: EntryId(id), slot: id as u32, resident: Stamp(1), stale }
}
