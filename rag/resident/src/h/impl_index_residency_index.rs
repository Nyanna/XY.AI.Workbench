use crate::d::index::Index;
use crate::g::index_residency::IndexResidency;
use crate::f::inner_index::InnerIndex;
use crate::a::residency_error_index::ResidencyErrorIndex;
use std::result::Result;
use std::sync::Arc;
use crate::a::residency_error_index::ResidencyErrorIndex::NotAttached;

impl IndexResidency {
    pub(crate) fn index(&self) -> Result<Arc<dyn Index>, ResidencyErrorIndex> {
        self.inner.index.get().cloned().ok_or_else(not_attached)
    }
}

pub(crate) fn not_attached() -> ResidencyErrorIndex {
    NotAttached
}
