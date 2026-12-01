use crate::a::d_type::DType;

pub(crate) const ALLSupported: [DType; 6] = [
    DType::F32,
    DType::F16,
    DType::BF16,
    DType::U8,
    DType::U32,
    DType::I64,
];
