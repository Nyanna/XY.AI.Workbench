use crate::a::d_type_d::DTypeD;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

/// Absolute score tolerance for the compute type; `None` for types without a scoring path.
pub(crate) fn tolerance(dtype: DTypeD) -> Option<f32> {
    match dtype {
        DTypeD::F32 => Some(1e-5),
        DTypeD::F16 => Some(1e-3),
        _ => None,
    }
}

#[cfg(test)]
#[path = "test/tolerance.rs"]
mod tests;
