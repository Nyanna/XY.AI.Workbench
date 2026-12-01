use crate::a::doorbell_cell::DoorbellCell;
use std::sync::atomic::Ordering;

impl DoorbellCell {
    pub(crate) fn store(&self, value: u64, order: Ordering) {
        self.atomic().store(value, order)
    }
}
