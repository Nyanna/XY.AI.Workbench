use crate::a::d_type_d::DTypeD;
use crate::b::index_spec::IndexSpec;
use crate::a::slot_class::SlotClass;

pub(crate) fn specResidency() -> IndexSpec {
    IndexSpec {
        class: SlotClass::C32,
        dim: 4,
        dtype: DTypeD::F32,
        segment_bytes: 4096,
    }
}
