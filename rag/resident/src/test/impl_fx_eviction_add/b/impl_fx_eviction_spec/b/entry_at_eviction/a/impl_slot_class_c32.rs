use crate::a::slot_class::SlotClass;

impl SlotClass {
    pub(crate) const C32: SlotClass = SlotClass(32);
}

#[path = "test/impl_slot_class_c32.rs"]
mod tests;
