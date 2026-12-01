use crate::a::d_type::DType;

impl DType {
    pub(crate) const fn size_in_bytes(self) -> usize {
        match self {
            DType::F32 => 4,
            DType::F16 => 2,
            DType::BF16 => 2,
            DType::U8 => 1,
            DType::U32 => 4,
            DType::I64 => 8,
        }
    }
}
