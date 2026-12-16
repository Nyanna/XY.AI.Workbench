use std::sync::atomic::Ordering::Acquire;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use std::ops::Index;

impl SlotStates {
    pub(crate) fn is_valid(&self, slot: SlotKernel) -> bool {
        if slot.0 >= self.slot_count {
            return false;
        }
        let idx = slot.0 as usize;
        self.words[idx / 64].load(Acquire) & (1u64 << (idx % 64)) != 0
    }
}
