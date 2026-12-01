use crate::a::fixed_layout::FixedLayout;
use crate::a::slot_kernel::SlotKernel;
use std::convert::From;
use std::ops::Range;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl FixedLayout {
    pub(crate) fn slot_range(&self, slot: SlotKernel) -> Option<Range<u64>> {
        if slot.0 >= self.count {
            return None;
        }
        let start = self.base + u64::from(slot.0) * u64::from(self.stride);
        Some(start..start + u64::from(self.stride))
    }
}
