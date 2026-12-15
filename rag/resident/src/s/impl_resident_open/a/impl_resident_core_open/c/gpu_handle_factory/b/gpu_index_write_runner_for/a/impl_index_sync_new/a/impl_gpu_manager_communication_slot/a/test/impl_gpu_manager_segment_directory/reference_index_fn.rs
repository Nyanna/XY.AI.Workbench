use crate::a::d_type::DTypeD;
use crate::d::reference_index::ReferenceIndex;
use std::sync::Arc;

pub(crate) fn reference_index(dtype: DTypeD) -> Arc<ReferenceIndex> {
    ReferenceIndex::new_shared(dtype)
}
