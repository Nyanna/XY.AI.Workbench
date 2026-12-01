use crate::c::advice_slot::AdviceSlot;
use crate::d::lazy_index_file::LazyIndexFile;
use std::clone::Clone;
use std::sync::Arc;

impl LazyIndexFile {
    pub(crate) fn advice_slot(&self) -> Arc<AdviceSlot> {
        Arc::clone(&self.advice)
    }
}
