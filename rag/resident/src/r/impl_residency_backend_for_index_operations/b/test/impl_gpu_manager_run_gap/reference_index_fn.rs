use crate::a::d_type_d::DTypeD;
use crate::d::reference_index::ReferenceIndex;
use std::sync::Arc;

pub(crate) fn reference_index(dtype: DTypeD) -> Arc<ReferenceIndex> {
    ReferenceIndex::new_shared(dtype)
}
