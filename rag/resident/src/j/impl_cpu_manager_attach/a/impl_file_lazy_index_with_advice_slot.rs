use crate::c::advice_slot::AdviceSlot;
use crate::f::file_lazy_index::FileLazyIndex;
use std::sync::Arc;

impl FileLazyIndex {
    /// Binds the slot that receives the hint target of the mapped file.
    pub(crate) fn with_advice_slot(mut self, advice: Arc<AdviceSlot>) -> Self {
        self.advice = advice;
        self
    }
}
