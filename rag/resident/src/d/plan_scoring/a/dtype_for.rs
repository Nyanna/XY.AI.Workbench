use crate::a::d_type::DType;
use crate::a::device_kind::DeviceKind;
use crate::a::precision::Precision;
use crate::a::precision_error::PrecisionError;
use crate::c::has_scoring_kernel::has_scoring_kernel;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn dtype_for(precision: Precision) -> Result<DType, PrecisionError> {
    let (dtype, name) = match precision {
        Precision::F32 => (DType::F32, "F32"),
        Precision::F16 => (DType::F16, "F16"),
        Precision::Bf16 => (DType::BF16, "Bf16"),
        Precision::Int8 => return Err(PrecisionError("Int8")),
    };
    if [DeviceKind::Cpu, DeviceKind::Gpu]
        .into_iter()
        .any(|kind| has_scoring_kernel(kind, dtype))
    {
        Ok(dtype)
    } else {
        Err(PrecisionError(name))
    }
}

#[cfg(test)]
#[path = "test/dtype_for.rs"]
mod tests;
