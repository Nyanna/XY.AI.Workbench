use crate::a::d_type_d::DTypeD;

pub(crate) fn is_supported_output(dtype: DTypeD) -> bool {
    matches!(dtype, DTypeD::F32 | DTypeD::F16 | DTypeD::BF16)
}

#[cfg(test)]
#[path = "test/is_supported_output.rs"]
mod tests;
