use crate::h::slot_lease::SlotLease;

impl SlotLease<'_> {
    pub(crate) fn hand_over(&mut self) {
        self.armed = false;
    }
}

#[cfg(test)]
#[path = "test/impl_slot_lease_hand_over.rs"]
mod tests;
