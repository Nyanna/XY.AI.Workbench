use crate::a::doorbell_cell::DoorbellCell;
use std::sync::atomic::Ordering;

impl DoorbellCell {
    pub(crate) fn load(&self, order: Ordering) -> u64 {
        self.atomic().load(order)
    }
}
