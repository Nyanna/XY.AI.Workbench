use crate::a::slot_class::SlotClass;

impl SlotClass {
    pub(crate) fn max_tokens(self) -> u32 {
        self.0
    }
}
