use crate::f::entry_address::EntryAddress;
use crate::c::segment_view::SegmentView;
use crate::a::slot_kernel::SlotKernel;
use std::convert::From;
use std::convert::TryFrom;
use std::option::Option::None;
use std::option::Option;

impl EntryAddress {
    /// Slot containing `addr`; `None` outside `range()`.
    pub(crate) fn slot_at(&self, addr: u64) -> Option<SlotKernel> {
        if !self.range.contains(&addr) {
            return None;
        }
        let index = (addr - self.range.start) / u64::from(self.view.slot_bytes());
        u32::try_from(index).ok().map(SlotKernel)
    }
}
