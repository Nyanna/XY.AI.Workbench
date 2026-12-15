use crate::a::d_type_d::DTypeD;
use crate::d::reference_index::ReferenceIndex;
use std::sync::Arc;

impl ReferenceIndex {
    pub(crate) fn new_shared(dtype: DTypeD) -> Arc<ReferenceIndex> {
        Arc::new(Self::new(dtype))
    }
}
