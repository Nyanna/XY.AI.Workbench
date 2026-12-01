use crate::a::fixed_layout::FixedLayout;
use crate::a::slot_kernel::SlotKernel;
use std::convert::From;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl FixedLayout {
    pub(crate) fn slot_of(&self, addr: u64) -> Option<SlotKernel> {
        let off = addr.checked_sub(self.base)?;
        let total = u64::from(self.stride) * u64::from(self.count);
        if off >= total {
            return None;
        }
        Some(SlotKernel((off / u64::from(self.stride)) as u32))
    }
}
