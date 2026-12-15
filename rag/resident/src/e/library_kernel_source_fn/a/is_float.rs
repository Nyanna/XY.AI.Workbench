use candle_core::DType;

pub(crate) fn is_float(d: DType) -> bool {
    matches!(
        d, candle_core::DType::F32 | candle_core::DType::F16 | candle_core::DType::BF16
    )
}
