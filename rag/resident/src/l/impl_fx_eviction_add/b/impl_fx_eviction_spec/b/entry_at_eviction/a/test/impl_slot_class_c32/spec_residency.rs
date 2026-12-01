use crate::a::d_type::DType;
use crate::b::index_spec::IndexSpec;
use crate::a::slot_class::SlotClass;

pub(crate) fn specResidency() -> IndexSpec {
    IndexSpec {
        class: SlotClass::C32,
        dim: 4,
        dtype: DType::F32,
        segment_bytes: 4096,
    }
}
