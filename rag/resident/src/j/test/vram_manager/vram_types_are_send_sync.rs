use crate::j::vram_manager::VramManager;
use crate::i::weight_set::WeightSet;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn vram_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<WeightSet>();
    check::<VramManager>();
}
