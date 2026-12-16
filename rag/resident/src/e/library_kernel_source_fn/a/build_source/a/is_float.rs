use candle_core::DType;

pub(crate) fn is_float(d: DType) -> bool {
    matches!(
        d, DType::F32 | DType::F16 | DType::BF16
    )
}
