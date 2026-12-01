use crate::c::bindings::Bindings;
use crate::b::entry_ref::EntryRef;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use std::cmp::Ord;
use std::ops::Range;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;

impl SlotAssignment {
    /// Smallest range covering all bound slots; `None` when nothing is bound.
    pub(crate) fn spanning_range(&self) -> Option<Range<u64>> {
        let guard = self.read();
        let mut span: Option<Range<u64>> = None;
        for &slot in guard.forward.keys() {
            let Ok(r) = self.byte_range(SlotKernel(slot)) else {
                continue;
            };
            span = Some(
                match span {
                    None => r,
                    Some(s) => s.start.min(r.start)..s.end.max(r.end),
                },
            );
        }
        span
    }
}
