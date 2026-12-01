use crate::m::impl_device_transfer_load_segment::a::impl_device_transfer_load_segment_blocking::a::impl_device_transfer_try_direct::a::direct_plan::DirectPlan;
use crate::a::entry_id::EntryId;
use crate::b::byte_range::ByteRange as IndexByteRange;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

/// Direct-copy eligibility of the ranges returned for the sorted, deduplicated `entries`.
pub(crate) fn plan_direct(
    ranges: &[IndexByteRange],
    entries: &[EntryId],
    align: u64,
) -> Option<DirectPlan> {
    let [range] = ranges else {
        return None;
    };
    let count = entries.len() as u64;
    if range.first != *entries.first()? || range.count != count {
        return None;
    }
    if range.len == 0 || range.count == 0 || range.len % range.count != 0 {
        return None;
    }
    let stride = range.len / range.count;
    if range.offset % align != 0 || stride % align != 0 {
        return None;
    }
    Some(DirectPlan {
        range: *range,
        stride,
    })
}
