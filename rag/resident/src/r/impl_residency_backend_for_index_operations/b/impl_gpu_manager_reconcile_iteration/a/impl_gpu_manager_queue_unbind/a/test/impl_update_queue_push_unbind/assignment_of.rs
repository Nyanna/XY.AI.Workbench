use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::a::segment_id::SegmentId;
use crate::e::slot_assignment::SlotAssignment;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn assignment_of(map: &AddressMap, segment: u64) -> Arc<SlotAssignment> {
    Arc::clone(map.get(SegmentId(segment)).unwrap().assignment())
}
