use crate::c::advice_slot::AdviceSlot;

impl AdviceSlot {
    pub(crate) fn is_bound(&self) -> bool {
        self.current().is_some()
    }
}
