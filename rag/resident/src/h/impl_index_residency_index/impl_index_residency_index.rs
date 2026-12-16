use crate::d::index::Index;
use crate::g::index_residency::IndexResidency;
use crate::f::inner_index::InnerIndex;
use crate::a::residency_error_index::ResidencyErrorIndex;
use crate::h::impl_index_residency_index::a::not_attached::not_attached;
use std::result::Result;
use std::sync::Arc;

impl IndexResidency {
    pub(crate) fn index(&self) -> Result<Arc<dyn Index>, ResidencyErrorIndex> {
        self.inner.index.get().cloned().ok_or_else(not_attached)
    }
}
