use crate::a::doorbell_cell::DoorbellCell;
use std::sync::atomic::Ordering;

impl DoorbellCell {
    #[cfg(test)]
    pub(crate) fn test_store(&self, value: u64, order: Ordering) {
        self.store(value, order)
    }
}
