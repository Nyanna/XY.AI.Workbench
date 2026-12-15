use crate::a::slot_states::SlotStates;
use std::iter::Iterator;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::Ordering::Acquire;

impl SlotStates {
    /// Per-word atomic copy of the valid bits; slot `i` is bit `i % 64` of word `i / 64`.
    pub(crate) fn snapshot_words(&self) -> Vec<u64> {
        self.words.iter().map(|w| w.load(Acquire)).collect()
    }
}
