use crate::a::d_type::DType;

pub(crate) fn is_supported_output(dtype: DType) -> bool {
    matches!(dtype, DType::F32 | DType::F16 | DType::BF16)
}

#[cfg(test)]
#[path = "test/is_supported_output.rs"]
mod tests;
