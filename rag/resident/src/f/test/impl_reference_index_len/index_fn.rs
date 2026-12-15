use crate::a::d_type::DTypeD;
use crate::d::reference_index::ReferenceIndex;

pub(crate) fn index() -> ReferenceIndex {
    ReferenceIndex::new(DTypeD::F32)
}
