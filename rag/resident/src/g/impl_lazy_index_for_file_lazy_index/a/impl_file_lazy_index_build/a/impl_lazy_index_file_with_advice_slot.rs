use crate::c::advice_slot::AdviceSlot;
use crate::d::lazy_index_file::LazyIndexFile;
use std::sync::Arc;

impl LazyIndexFile {
    /// Binds the slot that receives the memory mapping as hint target once it exists.
    pub(crate) fn with_advice_slot(mut self, slot: Arc<AdviceSlot>) -> Self {
        self.advice = slot;
        self
    }
}
