use crate::a::device_kind::DeviceKind::Cpu;
use crate::a::device_kind::DeviceKind::Gpu;
use crate::a::d_type_d::DTypeD;
use crate::a::precision_error::PrecisionError;
use crate::c::has_scoring_kernel::has_scoring_kernel;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

/// `dtype` if some device has a scoring kernel for it.
pub(crate) fn dtype_for(dtype: DTypeD) -> Result<DTypeD, PrecisionError> {
    if [Cpu, Gpu]
        .into_iter()
        .any(|kind| has_scoring_kernel(kind, dtype))
    {
        Ok(dtype)
    } else {
        Err(PrecisionError(dtype.to_safetensors()))
    }
}

#[cfg(test)]
#[path = "test/dtype_for.rs"]
mod tests;
