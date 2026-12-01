use crate::c::advice_slot::AdviceSlot;
use crate::b::advice_target::AdviceTarget;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::sync::Arc;

impl AdviceSlot {
    pub(crate) fn set(&self, target: Arc<dyn AdviceTarget>) {
        *self.target.write().unwrap_or_else(|e| e.into_inner()) = Some(target);
    }
}
