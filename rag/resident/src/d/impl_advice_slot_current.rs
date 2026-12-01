use crate::c::advice_slot::AdviceSlot;
use crate::b::advice_target::AdviceTarget;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;

impl AdviceSlot {
    pub(crate) fn current(&self) -> Option<Arc<dyn AdviceTarget>> {
        self.target.read().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
