use crate::a::d_type::DTypeD;
use crate::a::device_kind::DeviceKind;
use crate::a::precision_error::PrecisionError;
use crate::c::has_scoring_kernel::has_scoring_kernel;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::device_kind::DeviceKind::GpuKind;

/// `dtype` if some device has a scoring kernel for it.
pub(crate) fn dtype_for(dtype: DTypeD) -> Result<DTypeD, PrecisionError> {
    if [CpuKind, GpuKind]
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
