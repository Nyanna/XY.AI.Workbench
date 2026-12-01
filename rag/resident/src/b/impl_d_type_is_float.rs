use crate::a::d_type::DType;

impl DType {
    pub(crate) const fn is_float(self) -> bool {
        matches!(self, DType::F32 | DType::F16 | DType::BF16)
    }
}
