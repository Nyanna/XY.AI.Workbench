use crate::a::d_type::DType;
use crate::d::reference_index::ReferenceIndex;
use std::sync::Arc;

pub(crate) fn reference_index(dtype: DType) -> Arc<ReferenceIndex> {
    ReferenceIndex::new_shared(dtype)
}
