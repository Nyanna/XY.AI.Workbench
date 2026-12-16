use crate::a::d_type_d::DTypeD;
use crate::b::index_spec::IndexSpec;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;

pub(crate) fn index_specSubengine() -> IndexSpec {
    IndexSpec {
        class: SlotClass::custom(2).unwrap(),
        dim: 4,
        dtype: DTypeD::F32,
        segment_bytes: 1024,
    }
}
