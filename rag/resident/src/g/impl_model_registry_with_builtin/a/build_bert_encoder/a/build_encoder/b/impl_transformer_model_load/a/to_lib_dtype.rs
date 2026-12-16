use crate::a::d_type_d::DTypeD;
use candle_core::DType;

pub(crate) fn to_lib_dtype(d: DTypeD) -> DType {
    match d {
        DTypeD::F32 => DType::F32,
        DTypeD::F16 => DType::F16,
        DTypeD::BF16 => DType::BF16,
        DTypeD::U8 => DType::U8,
        DTypeD::U32 => DType::U32,
        DTypeD::I64 => DType::I64,
    }
}
