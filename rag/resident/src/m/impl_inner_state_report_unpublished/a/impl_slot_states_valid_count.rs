use std::sync::atomic::Ordering::Acquire;
use crate::a::slot_states::SlotStates;
use std::iter::Iterator;

impl SlotStates {
    pub(crate) fn valid_count(&self) -> u32 {
        self.words.iter().map(|w| w.load(Acquire).count_ones()).sum()
    }
}
