use crate::a::d_type::DType;

pub(crate) fn to_lib_dtype(d: DType) -> candle_core::DType {
    match d {
        DType::F32 => candle_core::DType::F32,
        DType::F16 => candle_core::DType::F16,
        DType::BF16 => candle_core::DType::BF16,
        DType::U8 => candle_core::DType::U8,
        DType::U32 => candle_core::DType::U32,
        DType::I64 => candle_core::DType::I64,
    }
}

#[cfg(test)]
#[path = "test/to_lib_dtype.rs"]
mod tests;
