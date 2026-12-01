use crate::c::advice_slot::AdviceSlot;
use std::ops::DerefMut;
use std::option::Option::None;

impl AdviceSlot {
    fn clear(&self) {
        *self.target.write().unwrap_or_else(|e| e.into_inner()) = None;
    }
}
