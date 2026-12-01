use std::option::Option;

pub(crate) fn align_upSegment(value: u64, align: u64) -> Option<u64> {
    value.checked_add(align - 1).map(|v| v & !(align - 1))
}
