use crate::a::doorbell_cell::DoorbellCell;
use std::sync::atomic::Ordering;

impl DoorbellCell {
    #[cfg(test)]
    pub(crate) fn test_load(&self, order: Ordering) -> u64 {
        self.load(order)
    }
}
