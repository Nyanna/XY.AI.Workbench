use crate::a::d_type::DType;
use crate::d::reference_index::ReferenceIndex;
use std::sync::Arc;

impl ReferenceIndex {
    pub(crate) fn new_shared(dtype: DType) -> Arc<ReferenceIndex> {
        Arc::new(Self::new(dtype))
    }
}
