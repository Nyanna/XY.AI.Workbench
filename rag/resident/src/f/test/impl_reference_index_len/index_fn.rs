use crate::a::d_type::DType;
use crate::d::reference_index::ReferenceIndex;

pub(crate) fn index() -> ReferenceIndex {
    ReferenceIndex::new(DType::F32)
}
