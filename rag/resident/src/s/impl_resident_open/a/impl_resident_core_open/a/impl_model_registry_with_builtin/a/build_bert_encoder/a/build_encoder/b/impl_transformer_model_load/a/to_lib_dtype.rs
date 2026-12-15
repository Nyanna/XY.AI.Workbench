use crate::a::d_type::DTypeD;

pub(crate) fn to_lib_dtype(d: DTypeD) -> candle_core::DType {
    match d {
        DTypeD::F32 => candle_core::DType::F32,
        DTypeD::F16 => candle_core::DType::F16,
        DTypeD::BF16 => candle_core::DType::BF16,
        DTypeD::U8 => candle_core::DType::U8,
        DTypeD::U32 => candle_core::DType::U32,
        DTypeD::I64 => candle_core::DType::I64,
    }
}

#[cfg(test)]
#[path = "test/to_lib_dtype.rs"]
mod tests;
